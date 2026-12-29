use bytes::Bytes;
use log::*;

use super::frame;
use super::Http3Error;
use super::Result;
use crate::codec;
use crate::codec::Decoder;
use crate::codec::Encoder;



pub const HTTP3_CONTROL_STREAM_TYPE: u64 = 0x0;
pub const HTTP3_PUSH_STREAM_TYPE: u64 = 0x1;
pub const QPACK_ENCODER_STREAM_TYPE: u64 = 0x2;
pub const QPACK_DECODER_STREAM_TYPE: u64 = 0x3;

const INIT_STATE_BUF_SIZE: usize = 16;
const MAX_STATE_BUF_SIZE: usize = (1 << 24) - 1;


#[derive(Debug)]
pub struct Http3Stream {

    local: bool,


    stream_id: u64,


    stream_type: Option<Http3StreamType>,


    frame_type: Option<u64>,


    state: Http3StateMachine,


    peer_initialized: bool,


    local_initialized: bool,


    write_finished: bool,


    data_event_triggered: bool,




    priority_initialized: bool,


    priority_update: Option<Vec<u8>>,



    header_block: Option<(Bytes, bool)>,
}

impl Http3Stream {

    pub fn new(stream_id: u64, local: bool) -> Http3Stream {
        let (stream_type, state) = match crate::connection::stream::is_bidi(stream_id) {

            true => (Some(Http3StreamType::Request), Http3StreamState::FrameType),



            false => (None, Http3StreamState::StreamType),
        };

        Http3Stream {
            local,
            stream_id,
            stream_type,

            frame_type: None,
            state: Http3StateMachine::new(state),

            peer_initialized: false,
            local_initialized: false,
            write_finished: false,
            data_event_triggered: false,
            priority_initialized: false,
            priority_update: None,
            header_block: None,
        }
    }




    fn check_frame_on_control_stream(&mut self, frame_type: u64) -> Result<()> {
        match (frame_type, self.peer_initialized) {

            (frame::SETTINGS_FRAME_TYPE, false) => self.peer_initialized = true,




            (_, false) => return Err(Http3Error::MissingSettings),




            (frame::SETTINGS_FRAME_TYPE, true) => return Err(Http3Error::FrameUnexpected),



            (frame::DATA_FRAME_TYPE, true) => return Err(Http3Error::FrameUnexpected),
            (frame::HEADERS_FRAME_TYPE, true) => return Err(Http3Error::FrameUnexpected),
            (frame::PUSH_PROMISE_FRAME_TYPE, true) => return Err(Http3Error::FrameUnexpected),

            (_, true) => (),
        }

        Ok(())
    }




    fn check_frame_on_request_stream(&mut self, frame_type: u64) -> Result<()> {
        match (frame_type, self.peer_initialized) {

            (frame::HEADERS_FRAME_TYPE, false) => self.peer_initialized = true,




            (frame::DATA_FRAME_TYPE, false) => return Err(Http3Error::FrameUnexpected),



            (frame::CANCEL_PUSH_FRAME_TYPE, _) => return Err(Http3Error::FrameUnexpected),
            (frame::SETTINGS_FRAME_TYPE, _) => return Err(Http3Error::FrameUnexpected),
            (frame::GOAWAY_FRAME_TYPE, _) => return Err(Http3Error::FrameUnexpected),
            (frame::MAX_PUSH_ID_FRAME_TYPE, _) => return Err(Http3Error::FrameUnexpected),





            (frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE, _) => {
                return Err(Http3Error::FrameUnexpected)
            }
            (frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE, _) => return Err(Http3Error::FrameUnexpected),


            _ => (),
        }

        Ok(())
    }


    fn check_frame_on_push_stream(&mut self, frame_type: u64) -> Result<()> {
        match frame_type {


            frame::CANCEL_PUSH_FRAME_TYPE => return Err(Http3Error::FrameUnexpected),
            frame::SETTINGS_FRAME_TYPE => return Err(Http3Error::FrameUnexpected),
            frame::PUSH_PROMISE_FRAME_TYPE => return Err(Http3Error::FrameUnexpected),
            frame::GOAWAY_FRAME_TYPE => return Err(Http3Error::FrameUnexpected),
            frame::MAX_PUSH_ID_FRAME_TYPE => return Err(Http3Error::FrameUnexpected),





            frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE => return Err(Http3Error::FrameUnexpected),
            frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE => return Err(Http3Error::FrameUnexpected),

            _ => (),
        }

        Ok(())
    }


    pub fn stream_type(&self) -> Option<Http3StreamType> {
        self.stream_type
    }


    fn set_stream_type(&mut self, stream_type: Http3StreamType) -> Result<()> {
        self.stream_type = Some(stream_type);

        let state = match stream_type {









            Http3StreamType::Control | Http3StreamType::Request => Http3StreamState::FrameType,




            Http3StreamType::Push => Http3StreamState::PushId,


            Http3StreamType::QpackEncoder => {
                self.peer_initialized = true;
                Http3StreamState::QpackEncoderInstruction
            }


            Http3StreamType::QpackDecoder => {
                self.peer_initialized = true;
                Http3StreamState::QpackDecoderInstruction
            }


            Http3StreamType::Unknown(_) => Http3StreamState::Skip,
        };


        self.transition_state(state, 1, true)?;

        Ok(())
    }


    pub fn parse_uni_stream_type(
        &mut self,
        conn: &mut crate::Connection,
    ) -> Result<Http3StreamType> {

        let type_id = self.read_and_parse_varint(conn)?;


        let stream_type = Http3StreamType::from_id(type_id)?;

        if let Err(e) = self.set_stream_type(stream_type) {
            conn.close(true, e.to_wire(), b"")?;
            return Err(e);
        }

        Ok(stream_type)
    }


    fn set_push_id(&mut self, push_id: u64) -> Result<()> {


        trace!(
            "stream {} set push id {:?}, transition state from {:?} to FrameType",
            self.stream_id,
            push_id,
            self.state()
        );









        self.transition_state(Http3StreamState::FrameType, 1, true)?;

        Ok(())
    }


    pub fn parse_push_id(&mut self, conn: &mut crate::Connection) -> Result<()> {

        let push_id = self.read_and_parse_varint(conn)?;

        if let Err(e) = self.set_push_id(push_id) {
            conn.close(true, e.to_wire(), b"")?;
            return Err(e);
        }

        Ok(())
    }


    fn set_frame_type(&mut self, frame_type: u64) -> Result<()> {
        trace!(
            "stream {} set frame type {:?}, transition state from {:?} to FramePayloadLen",
            self.stream_id,
            frame_type,
            self.state()
        );



        match self.stream_type {
            Some(Http3StreamType::Control) => {
                self.check_frame_on_control_stream(frame_type)?;
            }
            Some(Http3StreamType::Request) => {
                self.check_frame_on_request_stream(frame_type)?;
            }
            Some(Http3StreamType::Push) => {
                self.check_frame_on_push_stream(frame_type)?;
            }
            _ => return Err(Http3Error::FrameUnexpected),
        }

        self.frame_type = Some(frame_type);



        self.transition_state(Http3StreamState::FramePayloadLen, 1, true)?;

        Ok(())
    }


    pub fn parse_frame_type(&mut self, conn: &mut crate::Connection) -> Result<()> {

        let frame_type = self.read_and_parse_varint(conn)?;


        match self.set_frame_type(frame_type) {
            Err(Http3Error::FrameUnexpected) => {
                let msg = format!("unexpected frame type {frame_type}");
                conn.close(true, Http3Error::FrameUnexpected.to_wire(), msg.as_bytes())?;

                return Err(Http3Error::FrameUnexpected);
            }

            Err(e) => {
                let msg = format!("handle frame {frame_type} error");
                conn.close(true, e.to_wire(), msg.as_bytes())?;

                return Err(e);
            }

            _ => (),
        }

        Ok(())
    }


    fn set_frame_payload_len(&mut self, frame_payload_len: u64) -> Result<()> {
        let (state, resize) = match self.frame_type {


            Some(frame::DATA_FRAME_TYPE) => (Http3StreamState::Data, false),



            Some(
                frame::GOAWAY_FRAME_TYPE
                | frame::PUSH_PROMISE_FRAME_TYPE
                | frame::CANCEL_PUSH_FRAME_TYPE
                | frame::MAX_PUSH_ID_FRAME_TYPE
                | frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE
                | frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE,
            ) => {




                if frame_payload_len == 0 {
                    return Err(Http3Error::FrameError);
                }

                (Http3StreamState::FramePayload, true)
            }

            _ => (Http3StreamState::FramePayload, true),
        };


        self.transition_state(state, frame_payload_len as usize, resize)?;

        Ok(())
    }


    pub fn parse_frame_payload_length(&mut self, conn: &mut crate::Connection) -> Result<()> {

        let payload_len = self.read_and_parse_varint(conn)?;


        if Some(frame::DATA_FRAME_TYPE) == self.frame_type {
            trace!(
                "{:?} recv DATA frame on stream {}, payload_len={}",
                conn.trace_id(),
                self.stream_id,
                payload_len
            );
        }


        if let Err(e) = self.set_frame_payload_len(payload_len) {
            conn.close(true, e.to_wire(), b"")?;
            return Err(e);
        }

        Ok(())
    }




    fn read_and_fill_buffer(&mut self, conn: &mut crate::Connection) -> Result<()> {

        if self.state.ready() {
            return Ok(());
        }


        let buf = &mut self.state.buf[self.state.write_off..self.state.expected_len];

        let read = match conn.stream_read(self.stream_id, buf) {
            Ok((len, _)) => len,
            Err(e) => {
                trace!(
                    "{:?} stream {} read data from quic, error {:?}",
                    conn.trace_id(),
                    self.stream_id,
                    e
                );


                if e == crate::Error::Done {
                    self.reset_data_event_state();
                }


                return Err(e.into());
            }
        };

        self.state.increase_off(read);

        trace!(
            "{:?} read {} bytes from quic stream {}, state: write_off {} expected_len {}",
            conn.trace_id(),
            read,
            self.stream_id,
            self.state.write_off,
            self.state.expected_len
        );


        if !self.state.ready() {
            self.reset_data_event_state();

            return Err(Http3Error::Done);
        }

        Ok(())
    }


    fn read_and_parse_varint(&mut self, conn: &mut crate::Connection) -> Result<u64> {

        self.read_and_fill_buffer(conn)?;


        match self.state.parse_varint() {
            Ok(v) => Ok(v),
            Err(Http3Error::Done) => {



                self.read_and_fill_buffer(conn)?;
                let varint = self.state.parse_varint()?;
                Ok(varint)
            }
            Err(e) => Err(e),
        }
    }


    fn parse_frame_payload_inner(
        &mut self,
        conn: &mut crate::Connection,
    ) -> Result<(frame::Http3Frame, u64)> {

        self.read_and_fill_buffer(conn)?;


        self.reset_data_event_state();

        let payload_len = self.state.expected_len as u64;

        let frame = frame::Http3Frame::decode_payload(
            self.frame_type.unwrap(),
            payload_len,
            &self.state.buf,
        )?;




        self.transition_state(Http3StreamState::FrameType, 1, true)?;

        Ok((frame, payload_len))
    }


    pub fn parse_frame_payload(
        &mut self,
        conn: &mut crate::Connection,
    ) -> Result<(frame::Http3Frame, u64)> {
        match self.parse_frame_payload_inner(conn) {
            Ok(v) => Ok(v),
            Err(Http3Error::Done) => Err(Http3Error::Done),
            Err(e) => {
                error!(
                    "{:?} stream {} parse frame {:?} error {:?}",
                    conn.trace_id(),
                    self.stream_id,
                    self.frame_type,
                    e
                );

                conn.close(true, e.to_wire(), b"parse frame error")?;

                Err(e)
            }
        }
    }


    pub fn read_data_from_quic(
        &mut self,
        conn: &mut crate::Connection,
        out: &mut [u8],
    ) -> Result<(usize, bool)> {
        let expected_len = std::cmp::min(out.len(), self.state.remaining_len());


        let (len, fin) = match conn.stream_read(self.stream_id, &mut out[..expected_len]) {
            Ok(v) => v,
            Err(e) => {


                if e == crate::Error::Done {
                    self.reset_data_event_state();
                }

                return Err(e.into());
            }
        };


        self.state.increase_off(len);


        if !conn.stream_readable(self.stream_id) {
            self.reset_data_event_state();
        }



        if self.state.ready() {
            self.transition_state(Http3StreamState::FrameType, 1, true)?;
        }

        Ok((len, fin))
    }


    pub fn trigger_data_event(&mut self) -> bool {
        match self.data_event_triggered {
            false => {
                self.data_event_triggered = true;
                true
            }
            true => false,
        }
    }


    fn reset_data_event_state(&mut self) {
        self.data_event_triggered = false;
    }


    pub fn mark_read_finished(&mut self) {
        let _ = self.transition_state(Http3StreamState::ReadFinished, 0, false);
    }


    pub fn write_finished(&self) -> bool {
        self.write_finished
    }


    pub fn mark_write_finished(&mut self) {
        self.write_finished = true;
    }


    pub fn local_initialized(&self) -> bool {
        self.local_initialized
    }


    pub fn mark_local_initialized(&mut self) {
        self.local_initialized = true
    }


    pub fn priority_initialized(&self) -> bool {
        self.priority_initialized
    }


    pub fn mark_priority_initialized(&mut self) {
        self.priority_initialized = true
    }


    pub fn state(&self) -> Http3StreamState {
        self.state.state
    }


    fn transition_state(
        &mut self,
        new_state: Http3StreamState,
        new_len: usize,
        resize: bool,
    ) -> Result<()> {
        trace!(
            "stream {} state transition {:?} -> {:?}, new_len {}, resize {}",
            self.stream_id,
            self.state(),
            new_state,
            new_len,
            resize
        );

        self.state.transition(new_state, new_len, resize)
    }


    pub fn set_priority_update(&mut self, priority_update: Option<Vec<u8>>) {
        self.priority_update = priority_update;
    }


    pub fn take_priority_update(&mut self) -> Option<Vec<u8>> {
        self.priority_update.take()
    }


    pub fn has_priority_update(&self) -> bool {
        self.priority_update.is_some()
    }


    pub fn set_header_block(&mut self, header_block: Option<(Bytes, bool)>) {
        self.header_block = header_block;
    }


    pub fn take_header_block(&mut self) -> Option<(Bytes, bool)> {
        self.header_block.take()
    }


    pub fn has_header_block(&self) -> bool {
        self.header_block.is_some()
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Http3StreamType {
    Control,
    Request,
    Push,
    QpackEncoder,
    QpackDecoder,

    Unknown(u64),
}

impl Http3StreamType {

    pub fn from_id(type_id: u64) -> Result<Http3StreamType> {
        match type_id {
            HTTP3_CONTROL_STREAM_TYPE => Ok(Http3StreamType::Control),
            HTTP3_PUSH_STREAM_TYPE => Ok(Http3StreamType::Push),
            QPACK_ENCODER_STREAM_TYPE => Ok(Http3StreamType::QpackEncoder),
            QPACK_DECODER_STREAM_TYPE => Ok(Http3StreamType::QpackDecoder),

            _ => Ok(Http3StreamType::Unknown(type_id)),
        }
    }


}

#[derive(Debug)]
struct Http3StateMachine {

    state: Http3StreamState,


    buf: Vec<u8>,



    expected_len: usize,




    write_off: usize,
}

impl Http3StateMachine {
    fn new(state: Http3StreamState) -> Http3StateMachine {
        Http3StateMachine {
            state,

            buf: vec![0; INIT_STATE_BUF_SIZE],
            write_off: 0,

            expected_len: 1,
        }
    }

    fn ready(&self) -> bool {
        self.write_off == self.expected_len
    }

    fn resize(&mut self, new_len: usize, value: u8) {
        self.buf.resize(new_len, value);
    }

    fn remaining_len(&self) -> usize {
        self.expected_len - self.write_off
    }

    fn increase_off(&mut self, len: usize) {
        self.write_off += len;
    }

    fn transition(
        &mut self,
        new_state: Http3StreamState,
        new_len: usize,
        resize: bool,
    ) -> Result<()> {


        if resize {

            if new_len > MAX_STATE_BUF_SIZE {
                return Err(Http3Error::ExcessiveLoad);
            }


            self.resize(new_len, 0);
        }

        self.state = new_state;
        self.write_off = 0;
        self.expected_len = new_len;

        Ok(())
    }


    fn parse_varint(&mut self) -> Result<u64> {
        if self.write_off == 1 {

            self.expected_len = codec::decode_varint_len(self.buf[0]);

            self.buf.resize(self.expected_len, 0);
        }


        if !self.ready() {
            return Err(Http3Error::Done);
        }

        let mut b = &self.buf[..];
        let varint = b.read_varint()?;

        Ok(varint)
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Http3StreamState {

    StreamType,


    FrameType,


    FramePayloadLen,


    FramePayload,


    Data,


    PushId,


    QpackEncoderInstruction,


    QpackDecoderInstruction,


    Skip,


    ReadFinished,
}

#[doc(hidden)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::h3::frame::*;


    fn create_request_stream(stream_id: u64, local: bool) -> Result<Http3Stream> {
        let stream = Http3Stream::new(stream_id, local);
        assert_eq!(stream.stream_type, Some(Http3StreamType::Request));
        assert_eq!(stream.state(), Http3StreamState::FrameType);
        Ok(stream)
    }


    fn create_uni_stream(stream_id: u64, local: bool) -> Result<Http3Stream> {
        let stream = Http3Stream::new(stream_id, local);
        assert_eq!(stream.stream_type, None);
        assert_eq!(stream.state(), Http3StreamState::StreamType);
        Ok(stream)
    }


    pub fn read_and_parse_varint(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
    ) -> Result<u64> {

        read_and_fill_buffer(stream, cursor)?;


        match stream.state.parse_varint() {
            Ok(v) => Ok(v),
            Err(Http3Error::Done) => {


                read_and_fill_buffer(stream, cursor)?;
                let varint = stream.state.parse_varint()?;
                Ok(varint)
            }
            Err(e) => Err(e),
        }
    }


    fn parse_push_id(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
        expected_push_id: u64,
    ) -> Result<()> {

        let push_id = read_and_parse_varint(stream, cursor)?;
        assert_eq!(push_id, expected_push_id);

        stream.set_push_id(push_id)
    }


    fn parse_uni_stream_type(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
        expected_stream_type: u64,
    ) -> Result<()> {
        let stream_type = read_and_parse_varint(stream, cursor)?;
        assert_eq!(stream_type, expected_stream_type);
        stream.set_stream_type(Http3StreamType::from_id(stream_type).unwrap())?;

        Ok(())
    }


    fn parse_frame_type(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
        expected_frame_type: u64,
    ) -> Result<()> {
        let frame_type = read_and_parse_varint(stream, cursor)?;

        assert_eq!(frame_type, expected_frame_type);
        stream.set_frame_type(frame_type)?;

        Ok(())
    }


    fn parse_frame_payload_length(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
        expected_frame_payload_len: u64,
    ) -> Result<()> {
        let frame_payload_len = read_and_parse_varint(stream, cursor)?;

        assert_eq!(frame_payload_len, expected_frame_payload_len);
        stream.set_frame_payload_len(frame_payload_len)?;

        Ok(())
    }


    fn parse_frame_payload(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
    ) -> Result<(frame::Http3Frame, u64)> {

        read_and_fill_buffer(stream, cursor)?;


        stream.reset_data_event_state();

        let payload_len = stream.state.expected_len as u64;

        let frame = frame::Http3Frame::decode_payload(
            stream.frame_type.unwrap(),
            payload_len,
            &stream.state.buf,
        )?;




        stream.transition_state(Http3StreamState::FrameType, 1, true)?;

        Ok((frame, payload_len))
    }


    fn parse_and_discard_frame(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
    ) -> Result<()> {

        let frame_type = read_and_parse_varint(stream, cursor)?;
        stream.set_frame_type(frame_type)?;
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        let frame_payload_len = read_and_parse_varint(stream, cursor)?;
        stream.set_frame_payload_len(frame_payload_len)?;
        assert_eq!(stream.state(), Http3StreamState::FramePayload);


        parse_frame_payload(stream, cursor)?;
        assert_eq!(stream.state(), Http3StreamState::FrameType);

        Ok(())
    }


    fn read_data_from_quic(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
        out: &mut [u8],
    ) -> Result<usize> {

        let expected_len = std::cmp::min(out.len(), stream.state.remaining_len());

        let len = std::io::Read::read(cursor, &mut out[..expected_len]).unwrap();

        stream.state.increase_off(len);



        if stream.state.ready() {
            stream.transition_state(Http3StreamState::FrameType, 1, true)?;
        }

        Ok(len)
    }


    fn read_and_fill_buffer(
        stream: &mut Http3Stream,
        cursor: &mut std::io::Cursor<Vec<u8>>,
    ) -> Result<()> {

        if stream.state.ready() {
            return Ok(());
        }


        let buf = &mut stream.state.buf[stream.state.write_off..stream.state.expected_len];


        let read = std::io::Read::read(cursor, buf).unwrap();

        stream.state.increase_off(read);


        if !stream.state.ready() {
            return Err(Http3Error::Done);
        }

        Ok(())
    }


    #[test]
    fn uni_stream_type_id() {
        for (type_id, stream_type) in vec![

            (0x0, Http3StreamType::Control),
            (0x1, Http3StreamType::Push),

            (0x2, Http3StreamType::QpackEncoder),
            (0x3, Http3StreamType::QpackDecoder),
            (0x4, Http3StreamType::Unknown(0x4)),

            (33, Http3StreamType::Unknown(33)),
            (64, Http3StreamType::Unknown(64)),
        ] {
            assert_eq!(Http3StreamType::from_id(type_id), Ok(stream_type));
        }
    }


    #[test]
    fn stream_new() {
        for stream_id in vec![0, 1, 2, 3, 4, 5, 6, 7] {
            for local in [true, false] {
                let stream = Http3Stream::new(stream_id, local);
                let (stream_type, state) = match crate::connection::stream::is_bidi(stream_id) {
                    true => (Some(Http3StreamType::Request), Http3StreamState::FrameType),
                    false => (None, Http3StreamState::StreamType),
                };

                assert_eq!(stream.stream_type(), stream_type);
                assert_eq!(stream.state(), state);
                assert_eq!(stream.state.ready(), false);

                assert_eq!(stream.local_initialized(), false);
                assert_eq!(stream.local_initialized, false);
                assert_eq!(stream.peer_initialized, false);

                assert_eq!(stream.data_event_triggered, false);

                assert_eq!(stream.frame_type, None);
                assert_eq!(stream.has_priority_update(), false);

                assert_eq!(stream.has_header_block(), false);
                assert_eq!(stream.write_finished(), false);
            }
        }
    }


    #[test]
    fn state_transition_anti_dos() {
        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let frame = Http3Frame::Settings {
            max_field_section_size: None,
            qpack_max_table_capacity: None,
            qpack_blocked_streams: None,
            connect_protocol_enabled: None,
            raw: Some(vec![]),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += frame.encode(&mut d[len..]).unwrap();

        let mut b = &mut d[len..];

        b.write_varint(frame::GOAWAY_FRAME_TYPE).unwrap();
        b.write_varint(MAX_STATE_BUF_SIZE as u64 + 1).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(&mut stream, &mut cursor, frame::GOAWAY_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        assert_eq!(
            parse_frame_payload_length(&mut stream, &mut cursor, MAX_STATE_BUF_SIZE as u64 + 1),
            Err(Http3Error::ExcessiveLoad)
        );
    }


    #[test]
    fn mark_stream_read_finished() {

        let mut stream = create_request_stream(0, false).unwrap();


        stream.mark_read_finished();

        assert_eq!(stream.state(), Http3StreamState::ReadFinished);
        assert_eq!(stream.state.write_off, 0);
        assert_eq!(stream.state.expected_len, 0);
    }

    #[test]
    fn check_frame_on_control_stream() {

        for stream_id in vec![
            2,
            3,
        ] {
            let mut stream = Http3Stream::new(stream_id, false);
            assert_eq!(stream.peer_initialized, false);


            for frame_type in vec![
                frame::DATA_FRAME_TYPE,
                frame::HEADERS_FRAME_TYPE,
                frame::PUSH_PROMISE_FRAME_TYPE,
                frame::CANCEL_PUSH_FRAME_TYPE,

                frame::GOAWAY_FRAME_TYPE,
                frame::MAX_PUSH_ID_FRAME_TYPE,
                frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE,
                frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE,
            ] {
                assert_eq!(
                    stream.check_frame_on_control_stream(frame_type),
                    Err(Http3Error::MissingSettings)
                );
            }


            assert_eq!(
                stream.check_frame_on_control_stream(frame::SETTINGS_FRAME_TYPE),
                Ok(())
            );
            assert_eq!(stream.peer_initialized, true);


            assert_eq!(
                stream.check_frame_on_control_stream(frame::SETTINGS_FRAME_TYPE),
                Err(Http3Error::FrameUnexpected)
            );



            for frame_type in vec![
                frame::DATA_FRAME_TYPE,
                frame::HEADERS_FRAME_TYPE,
                frame::PUSH_PROMISE_FRAME_TYPE,
            ] {
                assert_eq!(
                    stream.check_frame_on_control_stream(frame_type),
                    Err(Http3Error::FrameUnexpected)
                );
            }
        }
    }

    #[test]
    fn check_frame_on_push_stream() {
        let mut stream = Http3Stream::new(0, false);

        for frame_type in vec![
            frame::PUSH_PROMISE_FRAME_TYPE,
            frame::CANCEL_PUSH_FRAME_TYPE,
            frame::SETTINGS_FRAME_TYPE,
            frame::GOAWAY_FRAME_TYPE,
            frame::MAX_PUSH_ID_FRAME_TYPE,
            frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE,
            frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE,
        ] {
            assert_eq!(
                stream.check_frame_on_push_stream(frame_type),
                Err(Http3Error::FrameUnexpected)
            );
        }

        for frame_type in vec![frame::DATA_FRAME_TYPE, frame::HEADERS_FRAME_TYPE] {
            assert_eq!(stream.check_frame_on_push_stream(frame_type), Ok(()));
        }
    }

    #[test]
    fn check_frame_on_request_stream() {

        for local in vec![
            true,
            false,
        ] {
            let mut stream = Http3Stream::new(0, local);
            assert_eq!(stream.peer_initialized, false);


            for frame_type in vec![
                frame::DATA_FRAME_TYPE,
                frame::CANCEL_PUSH_FRAME_TYPE,
                frame::SETTINGS_FRAME_TYPE,
                frame::GOAWAY_FRAME_TYPE,
                frame::MAX_PUSH_ID_FRAME_TYPE,
                frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE,
                frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE,
            ] {
                assert_eq!(
                    stream.check_frame_on_request_stream(frame_type),
                    Err(Http3Error::FrameUnexpected)
                );
            }


            assert_eq!(
                stream.check_frame_on_request_stream(frame::HEADERS_FRAME_TYPE),
                Ok(())
            );
            assert_eq!(stream.peer_initialized, true);








            for frame_type in vec![
                frame::CANCEL_PUSH_FRAME_TYPE,
                frame::SETTINGS_FRAME_TYPE,
                frame::GOAWAY_FRAME_TYPE,
                frame::MAX_PUSH_ID_FRAME_TYPE,
                frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE,
                frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE,
            ] {
                assert_eq!(
                    stream.check_frame_on_request_stream(frame_type),
                    Err(Http3Error::FrameUnexpected)
                );
            }
        }
    }

    #[test]
    fn trigger_data_event() {

        let mut stream = create_request_stream(0, false).unwrap();

        assert_eq!(stream.trigger_data_event(), true);
        assert_eq!(stream.data_event_triggered, true);
        assert_eq!(stream.trigger_data_event(), false);
        assert_eq!(stream.data_event_triggered, true);
        stream.reset_data_event_state();
        assert_eq!(stream.data_event_triggered, false);
        assert_eq!(stream.trigger_data_event(), true);
    }


    #[test]
    fn process_settings_frame_on_control_stream() {
        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        settings.encode(&mut d[len..]).unwrap();
        let expected_frame_payload_len: u64 = 6;


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_frame_type(&mut stream, &mut cursor, frame::SETTINGS_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);
        assert_eq!(stream.peer_initialized, true);


        parse_frame_payload_length(&mut stream, &mut cursor, expected_frame_payload_len).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayload);


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((settings, expected_frame_payload_len))
        );
        assert_eq!(stream.state(), Http3StreamState::FrameType);
    }


    #[test]
    fn process_empty_settings_frame_on_control_stream() {
        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let settings = Http3Frame::Settings {
            max_field_section_size: None,
            qpack_max_table_capacity: None,
            qpack_blocked_streams: None,
            connect_protocol_enabled: None,
            raw: Some(vec![]),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        settings.encode(&mut d[len..]).unwrap();
        let expected_frame_payload_len: u64 = 0;


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_frame_type(&mut stream, &mut cursor, frame::SETTINGS_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, expected_frame_payload_len).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayload);


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((settings, expected_frame_payload_len))
        );
        assert_eq!(stream.state(), Http3StreamState::FrameType);
    }


    #[test]
    fn process_duplicate_settings_on_control_stream() {





        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += settings.encode(&mut d[len..]).unwrap();
        let expected_frame_payload_len: u64 = 6;

        settings.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_frame_type(&mut stream, &mut cursor, frame::SETTINGS_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, expected_frame_payload_len).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayload);


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((settings, expected_frame_payload_len))
        );
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        assert_eq!(
            parse_frame_type(&mut stream, &mut cursor, frame::SETTINGS_FRAME_TYPE),
            Err(Http3Error::FrameUnexpected)
        );
    }


    #[test]
    fn process_goaway_frame_before_settings_on_control_stream() {





        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };

        let goaway = frame::Http3Frame::GoAway { id: 0 };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += goaway.encode(&mut d[len..]).unwrap();
        settings.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        assert_eq!(
            parse_frame_type(&mut stream, &mut cursor, frame::GOAWAY_FRAME_TYPE),
            Err(Http3Error::MissingSettings)
        );
    }


    #[test]
    fn process_goaway_frame_after_settings_on_control_stream() {
        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };

        let goaway = frame::Http3Frame::GoAway { id: 0 };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += settings.encode(&mut d[len..]).unwrap();
        goaway.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(&mut stream, &mut cursor, frame::GOAWAY_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, 1).unwrap();


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((goaway, 1))
        );
    }


    #[test]
    fn process_cancel_push_frame_before_settings_on_control_stream() {





        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };

        let cancel_push = frame::Http3Frame::CancelPush { push_id: 5 };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += cancel_push.encode(&mut d[len..]).unwrap();
        settings.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        assert_eq!(
            parse_frame_type(&mut stream, &mut cursor, frame::CANCEL_PUSH_FRAME_TYPE),
            Err(Http3Error::MissingSettings)
        );
    }


    #[test]
    fn process_cancel_push_frame_after_settings_on_control_stream() {
        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };

        let cancel_push = frame::Http3Frame::CancelPush { push_id: 5 };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += settings.encode(&mut d[len..]).unwrap();
        cancel_push.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(&mut stream, &mut cursor, frame::CANCEL_PUSH_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, 1).unwrap();


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((cancel_push, 1))
        );
    }


    #[test]
    fn process_max_push_id_frame_before_settings_on_control_stream() {





        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };

        let max_push_id = frame::Http3Frame::MaxPushId { push_id: 10 };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += max_push_id.encode(&mut d[len..]).unwrap();
        settings.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        assert_eq!(
            parse_frame_type(&mut stream, &mut cursor, frame::MAX_PUSH_ID_FRAME_TYPE),
            Err(Http3Error::MissingSettings)
        );
    }


    #[test]
    fn process_max_push_id_frame_after_settings_on_control_stream() {
        let mut d = vec![0; 40];
        let mut b = &mut d[..];

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };

        let max_push_id = frame::Http3Frame::MaxPushId { push_id: 10 };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += settings.encode(&mut d[len..]).unwrap();
        max_push_id.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(&mut stream, &mut cursor, frame::MAX_PUSH_ID_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, 1).unwrap();


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((max_push_id, 1))
        );
    }


    #[test]
    fn process_headers_frame_on_control_stream() {
        let mut d = vec![0; 40];
        let mut b = &mut d[..];


        let field_section = vec![0x65, 0x66, 0x67, 0x68, 0x69, 0x70, 0x71];
        let headers_frame = frame::Http3Frame::Headers { field_section };

        let raw_settings = vec![
            (SETTINGS_MAX_FIELD_SECTION_SIZE, 0),
            (SETTINGS_QPACK_MAX_TABLE_CAPACITY, 0),
            (SETTINGS_QPACK_BLOCKED_STREAMS, 0),
        ];

        let settings = frame::Http3Frame::Settings {
            max_field_section_size: Some(0),
            qpack_max_table_capacity: Some(0),
            qpack_blocked_streams: Some(0),
            connect_protocol_enabled: None,
            raw: Some(raw_settings),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += settings.encode(&mut d[len..]).unwrap();
        let expected_frame_payload_len: u64 = 6;
        headers_frame.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_frame_type(&mut stream, &mut cursor, frame::SETTINGS_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, expected_frame_payload_len).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayload);


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((settings, expected_frame_payload_len))
        );
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        assert_eq!(
            parse_frame_type(&mut stream, &mut cursor, frame::HEADERS_FRAME_TYPE),
            Err(Http3Error::FrameUnexpected)
        );
    }


    #[test]
    fn set_frame_type_on_qpack_stream() {

        for (stream_id, stream_type) in [
            (6, QPACK_ENCODER_STREAM_TYPE),
            (10, QPACK_DECODER_STREAM_TYPE),
        ] {
            let mut d = vec![0; 128];
            let mut b = &mut d[..];


            let mut stream = create_uni_stream(stream_id, false).unwrap();
            let _ = b.write_varint(stream_type).unwrap();


            let mut cursor = std::io::Cursor::new(d);


            assert!(parse_uni_stream_type(&mut stream, &mut cursor, stream_type).is_ok());

            assert_eq!(
                stream.set_frame_type(frame::HEADERS_FRAME_TYPE),
                Err(Http3Error::FrameUnexpected)
            );
        }
    }


    #[test]
    fn process_new_uni_stream_without_any_data() {

        for (stream_id, stream_type) in [
            (2, HTTP3_CONTROL_STREAM_TYPE),
            (6, QPACK_ENCODER_STREAM_TYPE),
            (10, QPACK_DECODER_STREAM_TYPE),
        ] {
            let mut d = vec![0; 128];
            let mut b = &mut d[..];


            let mut stream = create_uni_stream(stream_id, false).unwrap();
            let _ = b.write_varint(stream_type).unwrap();


            let mut cursor = std::io::Cursor::new(d);


            assert!(parse_uni_stream_type(&mut stream, &mut cursor, stream_type).is_ok());
        }


        for (stream_id, stream_type) in [
            (3, HTTP3_CONTROL_STREAM_TYPE),
            (7, QPACK_ENCODER_STREAM_TYPE),
            (11, QPACK_DECODER_STREAM_TYPE),
            (15, HTTP3_PUSH_STREAM_TYPE),
        ] {
            let mut d = vec![0; 128];
            let mut b = &mut d[..];


            let mut stream = create_uni_stream(stream_id, false).unwrap();
            let _ = b.write_varint(stream_type).unwrap();


            let mut cursor = std::io::Cursor::new(d);


            assert!(parse_uni_stream_type(&mut stream, &mut cursor, stream_type).is_ok());
        }
    }


    #[test]
    fn process_new_request_stream_without_any_data() {

        let mut stream = create_request_stream(0, false).unwrap();


        assert_eq!(stream.state.parse_varint(), Err(Http3Error::Done));
    }


    #[test]
    fn process_new_request_stream_with_header_and_data() {

        let mut stream = create_request_stream(0, false).unwrap();

        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let field_section = vec![0x65, 0x66, 0x67, 0x68, 0x69, 0x70, 0x71];
        let headers_frame = frame::Http3Frame::Headers {
            field_section: field_section.clone(),
        };

        let payload = vec![0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x80];
        let data_frame = frame::Http3Frame::Data {
            data: payload.clone(),
        };

        let len = headers_frame.encode(&mut b).unwrap();
        data_frame.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_frame_type(&mut stream, &mut cursor, frame::HEADERS_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, field_section.len() as u64).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayload);


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((headers_frame, field_section.len() as u64))
        );

        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_frame_type(&mut stream, &mut cursor, frame::DATA_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, payload.len() as u64).unwrap();
        assert_eq!(stream.state(), Http3StreamState::Data);


        let mut recv_buf = vec![0; payload.len()];
        assert_eq!(
            read_data_from_quic(&mut stream, &mut cursor, &mut recv_buf),
            Ok(payload.len())
        );
        assert_eq!(payload, recv_buf);


        assert_eq!(stream.state(), Http3StreamState::FrameType);
    }



    #[test]
    fn process_data_frame_before_headers_frame_on_request_stream() {






        let mut stream = create_request_stream(0, false).unwrap();

        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let data_frame = frame::Http3Frame::Data {
            data: vec![0x65, 0x66, 0x67, 0x68, 0x69, 0x70, 0x71],
        };
        data_frame.encode(&mut b).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        assert_eq!(
            parse_frame_type(&mut stream, &mut cursor, frame::DATA_FRAME_TYPE),
            Err(Http3Error::FrameUnexpected)
        );
    }


    #[test]
    fn process_new_push_stream_with_headers_and_data() {
        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let field_section = vec![0x65, 0x66, 0x67, 0x68, 0x69, 0x70, 0x71];
        let headers_frame = frame::Http3Frame::Headers {
            field_section: field_section.clone(),
        };

        let payload = vec![0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x80];
        let data_frame = frame::Http3Frame::Data {
            data: payload.clone(),
        };

        let expected_push_id = 1;


        let mut stream = create_uni_stream(3, false).unwrap();
        let mut len = b.write_varint(HTTP3_PUSH_STREAM_TYPE).unwrap();
        len += b.write_varint(expected_push_id).unwrap();
        len += headers_frame.encode(&mut d[len..]).unwrap();
        data_frame.encode(&mut d[len..]).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_PUSH_STREAM_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::PushId);


        let _ = parse_push_id(&mut stream, &mut cursor, expected_push_id).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_frame_type(&mut stream, &mut cursor, frame::HEADERS_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, field_section.len() as u64).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayload);


        assert_eq!(
            parse_frame_payload(&mut stream, &mut cursor),
            Ok((headers_frame, field_section.len() as u64))
        );
        assert_eq!(stream.state(), Http3StreamState::FrameType);


        parse_frame_type(&mut stream, &mut cursor, frame::DATA_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        parse_frame_payload_length(&mut stream, &mut cursor, payload.len() as u64).unwrap();
        assert_eq!(stream.state(), Http3StreamState::Data);


        let mut recv_buf = vec![0; payload.len()];
        assert_eq!(
            read_data_from_quic(&mut stream, &mut cursor, &mut recv_buf),
            Ok(payload.len())
        );
        assert_eq!(payload, recv_buf);

        assert_eq!(stream.state(), Http3StreamState::FrameType);
    }


    #[test]
    fn process_reserved_type_stream() {
        let mut d = vec![0; 20];
        let mut b = &mut d[..];


        let mut stream = create_uni_stream(2, false).unwrap();

        let reserved_stream_type = 33;
        let _ = b.write_varint(reserved_stream_type);


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, reserved_stream_type).unwrap();
        assert_eq!(stream.state(), Http3StreamState::Skip);
    }


    #[test]
    fn process_zero_length_goaway_frame_on_control_stream() {






        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let frame = Http3Frame::Settings {
            max_field_section_size: None,
            qpack_max_table_capacity: None,
            qpack_blocked_streams: None,
            connect_protocol_enabled: None,
            raw: Some(vec![]),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += frame.encode(&mut d[len..]).unwrap();

        let mut b = &mut d[len..];

        b.write_varint(frame::GOAWAY_FRAME_TYPE).unwrap();
        b.write_varint(0).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(&mut stream, &mut cursor, frame::GOAWAY_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        assert_eq!(
            parse_frame_payload_length(&mut stream, &mut cursor, 0),
            Err(Http3Error::FrameError)
        );
    }


    #[test]
    fn process_zero_length_push_promise_frame_on_request_stream() {
        let mut d = vec![0; 128];
        let mut b = &mut d[..];


        let mut stream = create_request_stream(0, false).unwrap();


        b.write_varint(frame::PUSH_PROMISE_FRAME_TYPE).unwrap();
        b.write_varint(0).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_frame_type(&mut stream, &mut cursor, frame::PUSH_PROMISE_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        assert_eq!(
            parse_frame_payload_length(&mut stream, &mut cursor, 0),
            Err(Http3Error::FrameError)
        );
    }


    #[test]
    fn process_zero_length_cancel_push_frame_on_control_stream() {
        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let frame = Http3Frame::Settings {
            max_field_section_size: None,
            qpack_max_table_capacity: None,
            qpack_blocked_streams: None,
            connect_protocol_enabled: None,
            raw: Some(vec![]),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += frame.encode(&mut d[len..]).unwrap();

        let mut b = &mut d[len..];

        b.write_varint(frame::CANCEL_PUSH_FRAME_TYPE).unwrap();
        b.write_varint(0).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(&mut stream, &mut cursor, frame::CANCEL_PUSH_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        assert_eq!(
            parse_frame_payload_length(&mut stream, &mut cursor, 0),
            Err(Http3Error::FrameError)
        );
    }


    #[test]
    fn process_zero_length_max_push_id_frame_on_control_stream() {
        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let frame = Http3Frame::Settings {
            max_field_section_size: None,
            qpack_max_table_capacity: None,
            qpack_blocked_streams: None,
            connect_protocol_enabled: None,
            raw: Some(vec![]),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += frame.encode(&mut d[len..]).unwrap();

        let mut b = &mut d[len..];

        b.write_varint(frame::MAX_PUSH_ID_FRAME_TYPE).unwrap();
        b.write_varint(0).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(&mut stream, &mut cursor, frame::MAX_PUSH_ID_FRAME_TYPE).unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        assert_eq!(
            parse_frame_payload_length(&mut stream, &mut cursor, 0),
            Err(Http3Error::FrameError)
        );
    }


    #[test]
    fn process_zero_length_priority_update_request_frame_on_control_stream() {
        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let frame = Http3Frame::Settings {
            max_field_section_size: None,
            qpack_max_table_capacity: None,
            qpack_blocked_streams: None,
            connect_protocol_enabled: None,
            raw: Some(vec![]),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += frame.encode(&mut d[len..]).unwrap();

        let mut b = &mut d[len..];

        b.write_varint(frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE)
            .unwrap();
        b.write_varint(0).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(
            &mut stream,
            &mut cursor,
            frame::PRIORITY_UPDATE_FRAME_REQUEST_TYPE,
        )
        .unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        assert_eq!(
            parse_frame_payload_length(&mut stream, &mut cursor, 0),
            Err(Http3Error::FrameError)
        );
    }


    #[test]
    fn process_zero_length_priority_update_push_frame_on_control_stream() {
        let mut d = vec![0; 128];
        let mut b = &mut d[..];

        let frame = Http3Frame::Settings {
            max_field_section_size: None,
            qpack_max_table_capacity: None,
            qpack_blocked_streams: None,
            connect_protocol_enabled: None,
            raw: Some(vec![]),
        };


        let mut stream = create_uni_stream(2, false).unwrap();
        let mut len = b.write_varint(HTTP3_CONTROL_STREAM_TYPE).unwrap();
        len += frame.encode(&mut d[len..]).unwrap();

        let mut b = &mut d[len..];

        b.write_varint(frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE)
            .unwrap();
        b.write_varint(0).unwrap();


        let mut cursor = std::io::Cursor::new(d);


        parse_uni_stream_type(&mut stream, &mut cursor, HTTP3_CONTROL_STREAM_TYPE).unwrap();


        parse_and_discard_frame(&mut stream, &mut cursor).unwrap();


        parse_frame_type(
            &mut stream,
            &mut cursor,
            frame::PRIORITY_UPDATE_FRAME_PUSH_TYPE,
        )
        .unwrap();
        assert_eq!(stream.state(), Http3StreamState::FramePayloadLen);


        assert_eq!(
            parse_frame_payload_length(&mut stream, &mut cursor, 0),
            Err(Http3Error::FrameError)
        );
    }

    #[test]
    fn set_and_take_last_priority_update() {
        let priority_update = vec![0x65, 0x66, 0x67, 0x68, 0x69, 0x70];


        let mut stream = create_uni_stream(2, false).unwrap();
        assert_eq!(stream.has_priority_update(), false);
        stream.set_priority_update(Some(priority_update.clone()));
        assert_eq!(stream.has_priority_update(), true);
        assert_eq!(stream.take_priority_update(), Some(priority_update));
        assert_eq!(stream.take_priority_update(), None);
    }

    #[test]
    fn set_and_take_header_block() {
        let header_block = Bytes::from(vec![0x65, 0x66, 0x67, 0x68, 0x69, 0x70]);
        let fin = true;


        let mut stream = create_request_stream(0, false).unwrap();
        assert_eq!(stream.has_header_block(), false);
        stream.set_header_block(Some((header_block.clone(), fin)));
        assert_eq!(stream.has_header_block(), true);
        assert_eq!(stream.take_header_block(), Some((header_block, fin)));
        assert_eq!(stream.take_header_block(), None);
    }
}

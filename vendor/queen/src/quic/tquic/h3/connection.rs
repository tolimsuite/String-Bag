use std::collections::hash_map;
use std::collections::VecDeque;
use std::convert::TryFrom;
use std::mem::MaybeUninit;
use std::sync::Arc;

use bytes::Bytes;
use bytes::BytesMut;
use log::*;

use super::frame;
use super::qpack;
use super::stream;
use super::Header;
use crate::codec;
use crate::codec::Decoder;
use crate::codec::Encoder;
use crate::connection::stream::StreamIdHashMap;
use crate::connection::Connection;
use crate::h3::Http3Config;
use crate::h3::Http3Error;
use crate::h3::Http3Event;
use crate::h3::Http3Handler;
use crate::h3::NameValue;
use crate::h3::Result;
use stream::Http3Stream;
use stream::Http3StreamState;
use stream::Http3StreamType;




const PRIORITY_URGENCY_LOWER_BOUND: u8 = 0;
const PRIORITY_URGENCY_UPPER_BOUND: u8 = 7;
const PRIORITY_URGENCY_DEFAULT: u8 = 3;





const PRIORITY_INCREMENTAL_DEFAULT: bool = false;

const PRIORITY_URGENCY_OFFSET: u8 = 124;

const INITIAL_UNI_STREAM_ID_CLIENT: u64 = 0x2;
const INITIAL_UNI_STREAM_ID_SERVER: u64 = 0x3;


pub struct Http3Connection {

    is_server: bool,


    streams: StreamIdHashMap<Http3Stream>,


    finished_streams: VecDeque<u64>,


    local_settings: Http3Settings,

    peer_settings: Http3Settings,


    qpack_encoder: qpack::QpackEncoder,

    qpack_decoder: qpack::QpackDecoder,


    local_qpack_streams: QpackStreams,

    peer_qpack_streams: QpackStreams,


    next_request_stream_id: u64,

    next_uni_stream_id: u64,


    local_control_stream_id: Option<u64>,

    peer_control_stream_id: Option<u64>,


    local_goaway_id: Option<u64>,

    peer_goaway_id: Option<u64>,







    max_push_id: Option<u64>,


    handler: Option<Arc<dyn Http3Handler>>,


    trace_id: String,
}

impl Http3Connection {

    fn new(config: &Http3Config, is_server: bool) -> Result<Http3Connection> {
        let initial_uni_stream_id = match is_server {
            true => INITIAL_UNI_STREAM_ID_SERVER,
            false => INITIAL_UNI_STREAM_ID_CLIENT,
        };

        Ok(Http3Connection {
            is_server,

            streams: Default::default(),

            finished_streams: VecDeque::new(),

            local_settings: Http3Settings {
                max_field_section_size: config.max_field_section_size,
                qpack_max_table_capacity: config.qpack_max_table_capacity,
                qpack_blocked_streams: config.qpack_blocked_streams,
                connect_protocol_enabled: None,
                raw: Default::default(),
            },

            peer_settings: Http3Settings {
                max_field_section_size: None,
                qpack_max_table_capacity: None,
                qpack_blocked_streams: None,
                connect_protocol_enabled: None,
                raw: Default::default(),
            },

            qpack_encoder: qpack::QpackEncoder::new(),
            qpack_decoder: qpack::QpackDecoder::new(),

            local_qpack_streams: QpackStreams {
                encoder_stream_id: None,
                decoder_stream_id: None,
            },

            peer_qpack_streams: QpackStreams {
                encoder_stream_id: None,
                decoder_stream_id: None,
            },

            next_request_stream_id: 0,
            next_uni_stream_id: initial_uni_stream_id,

            local_control_stream_id: None,
            peer_control_stream_id: None,

            local_goaway_id: None,
            peer_goaway_id: None,

            max_push_id: None,

            handler: None,

            trace_id: String::new(),
        })
    }




    pub fn new_with_quic_conn(
        conn: &mut Connection,
        config: &Http3Config,
    ) -> Result<Http3Connection> {


        #[allow(clippy::nonminimal_bool)]
        if !conn.is_server() && !(conn.is_established() || conn.is_in_early_data()) {
            error!(
                "{:?} Client must not create an HTTP/3 connection if the QUIC connection has not
                been established or is in early data, is_established {}, is_in_early_data {}",
                conn.trace_id(),
                conn.is_established(),
                conn.is_in_early_data()
            );
            return Err(Http3Error::InternalError);
        }


        let mut http3_conn = Http3Connection::new(config, conn.is_server())?;


        http3_conn.trace_id = conn.trace_id().to_string();


        http3_conn.open_critical_streams(conn)?;

        Ok(http3_conn)
    }



    fn get_or_create(&mut self, stream_id: u64, local: bool) -> Result<&mut Http3Stream> {
        match self.streams.entry(stream_id) {

            hash_map::Entry::Vacant(v) => {






                if !self.is_server && crate::stream::is_bidi(stream_id) && !local {
                    Err(Http3Error::StreamCreationError)
                } else {
                    trace!("{} create new stream {}", self.trace_id, stream_id);

                    Ok(v.insert(Http3Stream::new(stream_id, local)))
                }
            }


            hash_map::Entry::Occupied(v) => Ok(v.into_mut()),
        }
    }


    fn update_next_request_stream_id(&mut self) -> Result<()> {
        if self.next_request_stream_id >= 1 << 62 {
            return Err(Http3Error::IdError);
        }

        self.next_request_stream_id += 4;
        Ok(())
    }


    fn update_next_uni_stream_id(&mut self) -> Result<()> {
        if self.next_uni_stream_id >= 1 << 62 {
            return Err(Http3Error::IdError);
        }

        self.next_uni_stream_id += 4;
        Ok(())
    }


    pub fn set_events_handler(&mut self, handler: Arc<dyn Http3Handler>) {
        self.handler = Some(handler);
    }


    pub fn stream_new(&mut self, conn: &mut Connection) -> Result<u64> {
        self.stream_new_with_priority(conn, &Http3Priority::default())
    }


    pub fn stream_new_with_priority(
        &mut self,
        conn: &mut Connection,
        priority: &Http3Priority,
    ) -> Result<u64> {


        if self.peer_goaway_id.is_some() {
            return Err(Http3Error::IdError);
        }


        let stream_id = self.next_request_stream_id;


        conn.stream_new(stream_id, priority.map_to_quic(), priority.incremental)?;


        let mut stream = Http3Stream::new(stream_id, true);
        stream.mark_priority_initialized();
        self.streams.insert(stream_id, stream);



        self.update_next_request_stream_id()?;

        trace!("{} create new stream {}", self.trace_id, stream_id);
        Ok(stream_id)
    }


    pub fn stream_close(&mut self, conn: &mut Connection, stream_id: u64) -> Result<()> {
        if stream_id % 4 != 0 {

            return Err(Http3Error::InternalError);
        }

        if !self.streams.contains_key(&stream_id) {

            return Ok(());
        }

        if !conn.stream_finished(stream_id) {
            info!(
                "{:?} stream {} shutdown read prematurely",
                self.trace_id, stream_id
            );
            let _ = conn.stream_shutdown(stream_id, crate::Shutdown::Read, 0);
        }

        let stream = self.streams.get(&stream_id).unwrap();
        if !stream.write_finished() {
            info!(
                "{:?} stream {} shutdown write prematurely",
                self.trace_id, stream_id
            );
            let _ = conn.stream_shutdown(stream_id, crate::Shutdown::Write, 0);
        }

        self.stream_destroy(stream_id);
        Ok(())
    }


    pub fn stream_destroy(&mut self, stream_id: u64) {
        trace!("{} destroy stream {}", self.trace_id, stream_id);
        self.streams.remove(&stream_id);
    }


    pub fn stream_set_priority(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        priority: &Http3Priority,
    ) -> Result<()> {
        if !self.streams.contains_key(&stream_id) {

            return Ok(());
        }

        let urgency = priority.map_to_quic();
        conn.stream_set_priority(stream_id, urgency, priority.incremental)?;

        Ok(())
    }


    fn encode_header_fields<T: NameValue>(&mut self, headers: &[T]) -> Result<Bytes> {

        let max_field_section_size = self
            .peer_settings
            .max_field_section_size
            .unwrap_or(u64::MAX);





        let headers_size = headers.iter().fold(0, |header_size, h| {
            header_size + h.value().len() + h.name().len() + 32
        });

        if headers_size as u64 > max_field_section_size {
            return Err(Http3Error::ExcessiveLoad);
        }

        let mut header_block = BytesMut::zeroed(headers_size);
        match self.qpack_encoder.encode(headers, header_block.as_mut()) {
            Ok(v) => {
                header_block.truncate(v);
                Ok(header_block.freeze())
            }
            Err(_) => Err(Http3Error::InternalError),
        }
    }


    fn send_header_block(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        header_block: Bytes,
        fin: bool,
    ) -> Result<()> {

        let mut bytes = BytesMut::zeroed(10);
        let mut b = bytes.as_mut();

        let header_block_len = header_block.len();
        let mut frame_header_len = b.write_varint(frame::HEADERS_FRAME_TYPE)?;
        frame_header_len += b.write_varint(header_block_len as u64)?;



        match conn.stream_writable(stream_id, frame_header_len + header_block_len) {
            Ok(true) => (),
            Ok(false) => {
                info!(
                    "{:?} stream {} send frame HEADERS len {} fin {} blocked, capacity {}",
                    conn.trace_id(),
                    stream_id,
                    frame_header_len + header_block_len,
                    fin,
                    conn.stream_capacity(stream_id).unwrap_or(0)
                );


                let _ = conn.stream_want_write(stream_id, true);

                let stream = self.streams.get_mut(&stream_id).unwrap();




                stream.set_header_block(Some((header_block, fin)));





                return Err(Http3Error::StreamBlocked);
            }
            Err(e) => {
                if conn.stream_finished(stream_id) {
                    self.stream_destroy(stream_id);
                }

                return Err(e.into());
            }
        };


        bytes.truncate(frame_header_len);
        conn.stream_write(stream_id, bytes.freeze(), false)?;

        conn.stream_write(stream_id, header_block, fin)?;

        trace!(
            "{:?} stream {} send frame HEADERS len {} fin {}",
            conn.trace_id(),
            stream_id,
            header_block_len,
            fin
        );

        if let Some(stream) = self.streams.get_mut(&stream_id) {


            let _ = stream.take_header_block();


            stream.mark_local_initialized();

            if fin {
                stream.mark_write_finished();
            }
        }



        if fin && conn.stream_finished(stream_id) {
            self.stream_destroy(stream_id);
        }

        Ok(())
    }


    pub fn send_headers<T: NameValue>(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        headers: &[T],
        fin: bool,
    ) -> Result<()> {
        if stream_id % 4 != 0 || !self.streams.contains_key(&stream_id) {
            return Err(Http3Error::FrameUnexpected);
        }

        let stream = self.streams.get_mut(&stream_id).unwrap();
        if !stream.priority_initialized() {
            let priority = Http3Priority::default();
            conn.stream_set_priority(stream_id, priority.map_to_quic(), priority.incremental)?;
            stream.mark_priority_initialized();
        }

        let header_block = self.encode_header_fields(headers)?;
        self.send_header_block(conn, stream_id, header_block, fin)
    }


    pub fn send_body(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        mut body: Bytes,
        mut fin: bool,
    ) -> Result<usize> {

        if stream_id % 4 != 0 {
            return Err(Http3Error::FrameUnexpected);
        }


        let stream = self
            .streams
            .get_mut(&stream_id)
            .ok_or(Http3Error::FrameUnexpected)?;

        if let Some((header_block, write_fin)) = stream.take_header_block() {

            let write_fin = write_fin || (fin && body.is_empty());
            self.send_header_block(conn, stream_id, header_block, write_fin)?;





            return Err(Http3Error::NoError);
        }


        if !self
            .streams
            .get(&stream_id)
            .ok_or(Http3Error::FrameUnexpected)?
            .local_initialized()
        {

            return Err(Http3Error::FrameUnexpected);
        }


        if body.is_empty() && !fin {
            return Err(Http3Error::Done);
        }

        let send_capacity = match conn.stream_capacity(stream_id) {
            Ok(v) => v,
            Err(e) => {
                if conn.stream_finished(stream_id) {
                    self.stream_destroy(stream_id);
                }

                return Err(e.into());
            }
        };


        let overhead = 1 + codec::encode_varint_len(body.len() as u64);


        if send_capacity < overhead {
            let _ = conn.stream_writable(stream_id, overhead + 1);


            let _ = conn.stream_want_write(stream_id, true);
            return Err(Http3Error::Done);
        }


        let body_len = body.len();
        let frame_len = std::cmp::min(body_len, send_capacity - overhead);



        if frame_len < body_len {
            body.truncate(frame_len);
            fin = false;
        }


        if body.is_empty() && !fin {
            return Err(Http3Error::Done);
        }


        let mut bytes = BytesMut::zeroed(10);
        let mut b = bytes.as_mut();


        let mut len = b.write_varint(frame::DATA_FRAME_TYPE)?;
        len += b.write_varint(frame_len as u64)?;
        bytes.truncate(len);
        conn.stream_write(stream_id, bytes.freeze(), false)?;

        let written = conn.stream_write(stream_id, body, fin)?;

        trace!(
            "{:?} stream {} send DATA frame written {} body_len {} fin {}",
            conn.trace_id(),
            stream_id,
            written,
            body_len,
            fin
        );

        if written < body_len {





            let write_thresh = 2 + codec::encode_varint_len((body_len - written) as u64);
            let _ = conn.stream_writable(stream_id, write_thresh);


            let _ = conn.stream_want_write(stream_id, true);
        } else if fin {
            if conn.stream_finished(stream_id) {
                self.stream_destroy(stream_id);
            } else if let Some(stream) = self.streams.get_mut(&stream_id) {


                stream.mark_write_finished();
            }
        }


        Ok(written)
    }


    pub fn recv_body(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        out: &mut [u8],
    ) -> Result<usize> {
        let mut total_read = 0;



        while total_read < out.len() {
            let stream = self.streams.get_mut(&stream_id).ok_or(Http3Error::Done)?;

            if stream.state() != Http3StreamState::Data {
                break;
            }

            let (read, fin) = match stream.read_data_from_quic(conn, &mut out[total_read..]) {
                Ok(v) => v,
                Err(Http3Error::Done) => break,
                Err(e) => return Err(e),
            };

            total_read += read;


            if read == 0 || fin {
                break;
            }


            match self.process_readable_request_stream(conn, stream_id, false) {

                Ok(_) => unreachable!(),
                Err(Http3Error::Done) => (),
                Err(e) => return Err(e),
            };


            if conn.stream_finished(stream_id) {
                break;
            }
        }



        if conn.stream_finished(stream_id) {
            self.process_finished_stream(stream_id);
        }

        if total_read == 0 {
            return Err(Http3Error::Done);
        }

        Ok(total_read)
    }






    pub fn send_priority_update_for_request(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        priority: &Http3Priority,
    ) -> Result<()> {

        if self.is_server || self.local_control_stream_id.is_none() {
            return Err(Http3Error::FrameUnexpected);
        }


        if conn.get_streams().is_closed(stream_id) {
            return Err(Http3Error::FrameUnexpected);
        }









        if stream_id % 4 != 0 || stream_id > conn.get_streams().peer_max_streams(true) {
            return Err(Http3Error::IdError);
        }

        let urgency = priority.subject_to_bound();
        let mut field_value = format!("u={urgency}");
        if priority.incremental {
            field_value.push_str(",i");
        }

        let priority_field_value = field_value.into_bytes();
        let frame_payload_len = codec::encode_varint_len(stream_id) + priority_field_value.len();


        let overhead = 4
            + codec::encode_varint_len(stream_id)
            + codec::encode_varint_len(frame_payload_len as u64);

        let local_control_stream_id = self.local_control_stream_id.unwrap();


        match conn.stream_writable(
            local_control_stream_id,
            overhead + priority_field_value.len(),
        ) {
            Ok(true) => (),
            Ok(false) => {

                let _ = conn.stream_want_write(local_control_stream_id, true);
                return Err(Http3Error::StreamBlocked);
            }
            Err(e) => {
                return Err(e.into());
            }
        }

        trace!(
            "{:?} send frame PRIORITY_UPDATE for request {} with priority_field_value {:?}",
            conn.trace_id(),
            stream_id,
            priority_field_value,
        );

        let mut bytes = BytesMut::zeroed(overhead + priority_field_value.len());
        let frame = frame::Http3Frame::PriorityUpdateRequest {
            prioritized_element_id: stream_id,
            priority_field_value,
        };

        let frame_len = frame.encode(bytes.as_mut())?;
        bytes.truncate(frame_len);
        conn.stream_write(local_control_stream_id, bytes.freeze(), false)?;

        Ok(())
    }


    pub fn take_priority_update(&mut self, prioritized_element_id: u64) -> Result<Vec<u8>> {
        match self.streams.get_mut(&prioritized_element_id) {
            Some(stream) => stream.take_priority_update().ok_or(Http3Error::Done),
            None => Err(Http3Error::Done),
        }
    }


    pub fn send_goaway(&mut self, conn: &mut Connection, mut id: u64) -> Result<()> {


        if !self.is_server {
            id = 0;
        }



        if self.is_server && id % 4 != 0 {
            return Err(Http3Error::IdError);
        }

        if let Some(prev_goaway_id) = self.local_goaway_id {




            if id > prev_goaway_id {
                return Err(Http3Error::IdError);
            }
        }



        if let Some(stream_id) = self.local_control_stream_id {

            let mut bytes = BytesMut::zeroed(10);

            let frame = frame::Http3Frame::GoAway { id };
            let frame_len = frame.encode(bytes.as_mut())?;

            let stream_cap = conn.stream_capacity(stream_id)?;
            if stream_cap < frame_len {

                let _ = conn.stream_want_write(stream_id, true);
                return Err(Http3Error::StreamBlocked);
            }

            trace!("{:?} send GOAWAY frame {:?}", conn.trace_id(), frame);

            bytes.truncate(frame_len);
            conn.stream_write(stream_id, bytes.freeze(), false)?;

            self.local_goaway_id = Some(id);
            Ok(())
        } else {
            Err(Http3Error::InternalError)
        }
    }


    pub fn peer_raw_settings(&self) -> Option<&[(u64, u64)]> {
        self.peer_settings.raw.as_deref()
    }


    fn uni_stream_default_priority(stream_type: u64) -> (u8, bool) {
        match stream_type {


            stream::HTTP3_CONTROL_STREAM_TYPE
            | stream::QPACK_ENCODER_STREAM_TYPE
            | stream::QPACK_DECODER_STREAM_TYPE => (0, false),


            stream::HTTP3_PUSH_STREAM_TYPE => (127, true),



            _ => (255, false),
        }
    }


    fn open_uni_stream(&mut self, conn: &mut Connection, stream_type: u64) -> Result<u64> {
        let stream_id = self.next_uni_stream_id;

        let (urgency, incremental) = Self::uni_stream_default_priority(stream_type);



        conn.stream_new(stream_id, urgency, incremental)?;


        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();


        let len = b.write_varint(stream_type)?;
        bytes.truncate(len);
        conn.stream_write(stream_id, bytes.freeze(), false)?;



        self.update_next_uni_stream_id()?;

        Ok(stream_id)
    }


    fn open_qpack_encoder_stream(&mut self, conn: &mut Connection) -> Result<()> {
        let stream_id = self.open_uni_stream(conn, stream::QPACK_ENCODER_STREAM_TYPE)?;


        self.local_qpack_streams.encoder_stream_id = Some(stream_id);

        Ok(())
    }


    fn open_qpack_decoder_stream(&mut self, conn: &mut Connection) -> Result<()> {
        let stream_id = self.open_uni_stream(conn, stream::QPACK_DECODER_STREAM_TYPE)?;


        self.local_qpack_streams.decoder_stream_id = Some(stream_id);

        Ok(())
    }


    fn send_settings_frame(&mut self, conn: &mut Connection, stream_id: u64) -> Result<()> {
        let frame = frame::Http3Frame::Settings {
            max_field_section_size: self.local_settings.max_field_section_size,
            qpack_max_table_capacity: self.local_settings.qpack_max_table_capacity,
            qpack_blocked_streams: self.local_settings.qpack_blocked_streams,
            connect_protocol_enabled: self.local_settings.connect_protocol_enabled,
            raw: Default::default(),
        };

        let mut bytes = BytesMut::zeroed(128);
        let frame_len = frame.encode(bytes.as_mut())?;
        bytes.truncate(frame_len);


        conn.stream_write(stream_id, bytes.freeze(), false)?;

        trace!(
            "{:?} send SETTINGS frame on stream {} len {}",
            conn.trace_id(),
            stream_id,
            frame_len
        );

        Ok(())
    }


    fn open_control_stream(&mut self, conn: &mut Connection) -> Result<()> {
        let stream_id = match self.open_uni_stream(conn, stream::HTTP3_CONTROL_STREAM_TYPE) {
            Ok(v) => v,
            Err(e) => {
                error!("{:?} open control stream failed: {:?}", conn.trace_id(), e);

                if e == Http3Error::Done {
                    return Err(Http3Error::InternalError);
                }

                return Err(e);
            }
        };


        self.local_control_stream_id = Some(stream_id);


        self.send_settings_frame(conn, stream_id)?;

        Ok(())
    }


    fn open_critical_streams(&mut self, conn: &mut Connection) -> Result<()> {






        match self.open_control_stream(conn) {
            Ok(_) => (),

            Err(e) => {
                conn.close(true, e.to_wire(), b"open control stream failed")?;
                return Err(e);
            }
        };



        self.open_qpack_encoder_stream(conn).ok();
        self.open_qpack_decoder_stream(conn).ok();

        Ok(())
    }


    fn register_control_stream(&mut self, conn: &mut Connection, stream_id: u64) -> Result<()> {

        if self.peer_control_stream_id.is_some() {
            error!(
                "{:?} received multiple control stream {}",
                conn.trace_id(),
                stream_id
            );





            conn.close(
                true,
                Http3Error::StreamCreationError.to_wire(),
                b"multiple control streams received",
            )?;
            return Err(Http3Error::StreamCreationError);
        }

        trace!(
            "{:?} open peer's control stream {}",
            conn.trace_id(),
            stream_id
        );

        self.peer_control_stream_id = Some(stream_id);
        Ok(())
    }


    fn register_qpack_encoder_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
    ) -> Result<()> {

        if self.peer_qpack_streams.encoder_stream_id.is_some() {
            error!(
                "{:?} received multiple QPACK encoder stream {}",
                conn.trace_id(),
                stream_id
            );






            conn.close(
                true,
                Http3Error::StreamCreationError.to_wire(),
                b"multiple QPACK encoder streams received",
            )?;
            return Err(Http3Error::StreamCreationError);
        }

        trace!(
            "{:?} open peer's QPACK encoder stream {}",
            conn.trace_id(),
            stream_id
        );

        self.peer_qpack_streams.encoder_stream_id = Some(stream_id);
        Ok(())
    }


    fn register_qpack_decoder_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
    ) -> Result<()> {

        if self.peer_qpack_streams.decoder_stream_id.is_some() {
            error!(
                "{:?} received multiple QPACK decoder stream {}",
                conn.trace_id(),
                stream_id
            );






            conn.close(
                true,
                Http3Error::StreamCreationError.to_wire(),
                b"multiple QPACK decoder streams received",
            )?;
            return Err(Http3Error::StreamCreationError);
        }

        trace!(
            "{:?} open peer's QPACK decoder stream {}",
            conn.trace_id(),
            stream_id
        );

        self.peer_qpack_streams.decoder_stream_id = Some(stream_id);
        Ok(())
    }


    fn register_critical_stream(
        &mut self,
        conn: &mut Connection,
        stream_type: Http3StreamType,
        stream_id: u64,
    ) -> Result<()> {
        match stream_type {
            Http3StreamType::Control => {
                self.register_control_stream(conn, stream_id)?;
            }
            Http3StreamType::QpackEncoder => {
                self.register_qpack_encoder_stream(conn, stream_id)?;
            }
            Http3StreamType::QpackDecoder => {
                self.register_qpack_decoder_stream(conn, stream_id)?;
            }
            _ => unreachable!(),
        }

        Ok(())
    }


    fn on_headers_frame_received(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        field_section: Vec<u8>,
    ) -> Result<(u64, Http3Event)> {

        let max_field_section_size = self
            .local_settings
            .max_field_section_size
            .unwrap_or(u64::MAX);

        let headers = match self
            .qpack_decoder
            .decode(&field_section[..], max_field_section_size)
        {
            Ok(v) => v.0,
            Err(e) => {
                error!(
                    "{:?} stream {} qpack decode error: {:?}",
                    conn.trace_id(),
                    stream_id,
                    e
                );

                conn.close(true, e.to_wire(), b"qpack decompression failed")?;
                return Err(e);
            }
        };

        let headers_event = Http3Event::Headers {
            headers,
            fin: conn.stream_finished(stream_id),
        };

        Ok((stream_id, headers_event))
    }


    fn on_data_frame_received(
        &mut self,
        _conn: &mut Connection,
        _stream_id: u64,
    ) -> Result<(u64, Http3Event)> {

        Err(Http3Error::Done)
    }


    fn on_goaway_frame_received(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        id: u64,
    ) -> Result<(u64, Http3Event)> {





        if !self.is_server && id % 4 != 0 {
            conn.close(
                true,
                Http3Error::FrameUnexpected.to_wire(),
                b"client received GOAWAY on non-request stream",
            )?;

            return Err(Http3Error::IdError);
        }







        if let Some(prev_id) = self.peer_goaway_id {
            if id > prev_id {
                error!(
                    "{:?} recv GOAWAY on stream {} carries a larger ID {} than previously received {}",
                    conn.trace_id(),
                    stream_id,
                    id,
                    prev_id
                );

                conn.close(
                    true,
                    Http3Error::IdError.to_wire(),
                    b"GOAWAY carries a larger ID than previously received",
                )?;
                return Err(Http3Error::IdError);
            }
        }

        self.peer_goaway_id = Some(id);
        Ok((id, Http3Event::GoAway))
    }


    fn on_max_push_id_frame_received(
        &mut self,
        conn: &mut Connection,
        _stream_id: u64,
        push_id: u64,
    ) -> Result<(u64, Http3Event)> {


        if !self.is_server {
            conn.close(
                true,
                Http3Error::FrameUnexpected.to_wire(),
                b"MAX_PUSH_ID received by client",
            )?;

            return Err(Http3Error::FrameUnexpected);
        }




        if Some(push_id) < self.max_push_id {
            conn.close(
                true,
                Http3Error::IdError.to_wire(),
                b"MAX_PUSH_ID reduced the max push ID",
            )?;

            return Err(Http3Error::IdError);
        }

        self.max_push_id = Some(push_id);
        Err(Http3Error::Done)
    }


    fn on_push_promise_frame_received(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        push_id: u64,
        _field_section: Vec<u8>,
    ) -> Result<(u64, Http3Event)> {


        if self.is_server {
            conn.close(
                true,
                Http3Error::FrameUnexpected.to_wire(),
                b"PUSH_PROMISE received by server",
            )?;

            return Err(Http3Error::FrameUnexpected);
        }



        if stream_id % 4 != 0 {
            conn.close(
                true,
                Http3Error::FrameUnexpected.to_wire(),
                b"PUSH_PROMISE received on non-request stream",
            )?;

            return Err(Http3Error::FrameUnexpected);
        }





        if Some(push_id) > self.max_push_id {
            conn.close(
                true,
                Http3Error::IdError.to_wire(),
                b"PUSH_PROMISE uses a larger push ID than the client has advertised",
            )?;

            return Err(Http3Error::IdError);
        }


        Err(Http3Error::Done)
    }


    fn on_cancel_push_frame_received(
        &mut self,
        _conn: &mut Connection,
        _stream_id: u64,
        _push_id: u64,
    ) -> Result<(u64, Http3Event)> {

        Err(Http3Error::Done)
    }


    fn on_priority_update_request_frame_received(
        &mut self,
        conn: &mut Connection,
        _stream_id: u64,
        prioritized_element_id: u64,
        priority_field_value: Vec<u8>,
    ) -> Result<(u64, Http3Event)> {



        if !self.is_server {
            conn.close(
                true,
                Http3Error::FrameUnexpected.to_wire(),
                b"client received PRIORITY_UPDATE",
            )?;

            return Err(Http3Error::FrameUnexpected);
        }




        if prioritized_element_id % 4 != 0 {
            conn.close(
                true,
                Http3Error::IdError.to_wire(),
                b"PRIORITY_UPDATE for request stream with unexpected ID",
            )?;

            return Err(Http3Error::IdError);
        }




        let max_stream_id_limit = conn.get_streams().max_streams(true) * 4;
        if prioritized_element_id > max_stream_id_limit {
            conn.close(
                true,
                Http3Error::IdError.to_wire(),
                b"PRIORITY_UPDATE for request stream beyond the stream limits",
            )?;

            return Err(Http3Error::IdError);
        }


        if conn.get_streams().is_closed(prioritized_element_id) {
            trace!(
                "{:?} received PRIORITY_UPDATE for closed stream {}",
                conn.trace_id(),
                prioritized_element_id
            );
            return Err(Http3Error::Done);
        }












        let stream = match self.get_or_create(prioritized_element_id, false) {
            Ok(v) => v,
            Err(e) => {
                conn.close(true, e.to_wire(), b"")?;
                return Err(e);
            }
        };

        let had_priority_update = stream.has_priority_update();
        stream.set_priority_update(Some(priority_field_value));

        match had_priority_update {
            false => Ok((prioritized_element_id, Http3Event::PriorityUpdate)),

            true => Err(Http3Error::Done),
        }
    }


    fn on_priority_update_push_frame_received(
        &mut self,
        conn: &mut Connection,
        _stream_id: u64,
        _prioritized_element_id: u64,
    ) -> Result<(u64, Http3Event)> {



        if !self.is_server {
            conn.close(
                true,
                Http3Error::FrameUnexpected.to_wire(),
                b"client received PRIORITY_UPDATE",
            )?;

            return Err(Http3Error::FrameUnexpected);
        }







        Err(Http3Error::Done)
    }


    fn process_frame(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        frame: frame::Http3Frame,
        payload_len: u64,
    ) -> Result<(u64, Http3Event)> {
        trace!(
            "{:?} stream {} recv frame {:?}, payload_len={}",
            conn.trace_id(),
            stream_id,
            frame,
            payload_len
        );

        match frame {
            frame::Http3Frame::Settings {
                max_field_section_size,
                qpack_max_table_capacity,
                qpack_blocked_streams,
                connect_protocol_enabled,
                raw,
                ..
            } => {
                self.peer_settings = Http3Settings {
                    max_field_section_size,
                    qpack_max_table_capacity,
                    qpack_blocked_streams,
                    connect_protocol_enabled,
                    raw,
                };
            }

            frame::Http3Frame::Headers { field_section } => {
                return self.on_headers_frame_received(conn, stream_id, field_section);
            }

            frame::Http3Frame::Data { .. } => {
                return self.on_data_frame_received(conn, stream_id);
            }

            frame::Http3Frame::GoAway { id } => {
                return self.on_goaway_frame_received(conn, stream_id, id);
            }

            frame::Http3Frame::MaxPushId { push_id } => {
                return self.on_max_push_id_frame_received(conn, stream_id, push_id);
            }

            frame::Http3Frame::PushPromise {
                push_id,
                field_section,
            } => {
                return self.on_push_promise_frame_received(
                    conn,
                    stream_id,
                    push_id,
                    field_section,
                );
            }

            frame::Http3Frame::CancelPush { push_id } => {
                return self.on_cancel_push_frame_received(conn, stream_id, push_id);
            }

            frame::Http3Frame::PriorityUpdateRequest {
                prioritized_element_id,
                priority_field_value,
            } => {
                return self.on_priority_update_request_frame_received(
                    conn,
                    stream_id,
                    prioritized_element_id,
                    priority_field_value,
                );
            }

            frame::Http3Frame::PriorityUpdatePush {
                prioritized_element_id,
                ..
            } => {
                return self.on_priority_update_push_frame_received(
                    conn,
                    stream_id,
                    prioritized_element_id,
                );
            }

            frame::Http3Frame::Unknown { .. } => (),
        }

        Err(Http3Error::Done)
    }


    fn process_readable_qpack_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
    ) -> Result<(u64, Http3Event)> {
        let mut d: [u8; 4096] = unsafe {
            #[allow(clippy::uninit_assumed_init, invalid_value)]
            MaybeUninit::uninit().assume_init()
        };


        loop {
            conn.stream_read(stream_id, &mut d)?;
        }
    }





    fn process_readable_push_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        polling: bool,
    ) -> Result<(u64, Http3Event)> {



        while let Some(stream) = self.streams.get_mut(&stream_id) {
            match stream.state() {
                Http3StreamState::PushId => {
                    stream.parse_push_id(conn)?;
                }

                Http3StreamState::FrameType => {
                    stream.parse_frame_type(conn)?;
                }

                Http3StreamState::FramePayloadLen => {
                    stream.parse_frame_payload_length(conn)?;
                }

                Http3StreamState::FramePayload => {


                    if !polling {
                        break;
                    }

                    let (frame, payload_len) = stream.parse_frame_payload(conn)?;
                    match self.process_frame(conn, stream_id, frame, payload_len) {
                        Ok(ev) => return Ok(ev),

                        Err(Http3Error::Done) => {

                            if conn.stream_finished(stream_id) {
                                break;
                            }
                        }
                        Err(e) => return Err(e),
                    };
                }

                Http3StreamState::Data => {


                    if !polling || !stream.trigger_data_event() {
                        break;
                    }
                    return Ok((stream_id, Http3Event::Data));
                }

                Http3StreamState::ReadFinished => break,

                _ => unreachable!(),
            }
        }

        Err(Http3Error::Done)
    }


    fn process_readable_control_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
    ) -> Result<(u64, Http3Event)> {



        while let Some(stream) = self.streams.get_mut(&stream_id) {
            match stream.state() {
                Http3StreamState::FrameType => {
                    stream.parse_frame_type(conn)?;
                }

                Http3StreamState::FramePayloadLen => {
                    stream.parse_frame_payload_length(conn)?;
                }

                Http3StreamState::FramePayload => {
                    let (frame, payload_len) = stream.parse_frame_payload(conn)?;
                    match self.process_frame(conn, stream_id, frame, payload_len) {
                        Ok(ev) => return Ok(ev),

                        Err(Http3Error::Done) => (),
                        Err(e) => return Err(e),
                    };
                }

                _ => unreachable!(),
            }
        }

        Err(Http3Error::Done)
    }


    fn process_new_uni_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        stream_type: Http3StreamType,
    ) -> Result<()> {
        match stream_type {
            Http3StreamType::Control
            | Http3StreamType::QpackEncoder
            | Http3StreamType::QpackDecoder => {

                self.register_critical_stream(conn, stream_type, stream_id)?;
            }

            Http3StreamType::Push => {



                if self.is_server {
                    error!(
                        "{:?} server received push stream {}",
                        conn.trace_id(),
                        stream_id
                    );

                    conn.close(
                        true,
                        Http3Error::StreamCreationError.to_wire(),
                        b"server received push stream",
                    )?;
                    return Err(Http3Error::StreamCreationError);
                }
            }

            Http3StreamType::Unknown(type_id) => {
                error!(
                    "{:?} received unknown type {} stream {}",
                    conn.trace_id(),
                    type_id,
                    stream_id
                );

            }


            Http3StreamType::Request => unreachable!(),
        }

        Ok(())
    }





    fn process_readable_uni_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        polling: bool,
    ) -> Result<(u64, Http3Event)> {
        let stream = match self.streams.get_mut(&stream_id) {
            Some(stream) => stream,
            None => return Err(Http3Error::Done),
        };


        if stream.state() == Http3StreamState::StreamType {
            let stream_type = stream.parse_uni_stream_type(conn)?;
            self.process_new_uni_stream(conn, stream_id, stream_type)?;
        }

        let stream = self.streams.get(&stream_id).unwrap();
        match stream.stream_type().unwrap() {
            Http3StreamType::Control => {
                return self.process_readable_control_stream(conn, stream_id);
            }

            Http3StreamType::Push => {
                return self.process_readable_push_stream(conn, stream_id, polling);
            }



            Http3StreamType::QpackEncoder | Http3StreamType::QpackDecoder => {
                return self.process_readable_qpack_stream(conn, stream_id);
            }

            Http3StreamType::Unknown(_) => {

                conn.stream_shutdown(stream_id, crate::Shutdown::Read, 0x100)?;
            }

            Http3StreamType::Request => unreachable!(),
        }

        Err(Http3Error::Done)
    }





    fn process_readable_request_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        polling: bool,
    ) -> Result<(u64, Http3Event)> {



        while let Some(stream) = self.streams.get_mut(&stream_id) {
            match stream.state() {
                Http3StreamState::FrameType => {
                    stream.parse_frame_type(conn)?;
                }

                Http3StreamState::FramePayloadLen => {
                    stream.parse_frame_payload_length(conn)?;
                }

                Http3StreamState::FramePayload => {

                    if !polling {
                        break;
                    }

                    let (frame, payload_len) = stream.parse_frame_payload(conn)?;
                    match self.process_frame(conn, stream_id, frame, payload_len) {
                        Ok(ev) => return Ok(ev),


                        Err(Http3Error::Done) => {


                            if conn.stream_finished(stream_id) {
                                break;
                            }
                        }
                        Err(e) => return Err(e),
                    };
                }

                Http3StreamState::Data => {


                    if !polling || !stream.trigger_data_event() {
                        break;
                    }
                    return Ok((stream_id, Http3Event::Data));
                }

                Http3StreamState::ReadFinished => break,

                _ => unreachable!(),
            }
        }

        Err(Http3Error::Done)
    }





    fn process_readable_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
        polling: bool,
    ) -> Result<(u64, Http3Event)> {

        if let Err(e) = self.get_or_create(stream_id, false) {
            trace!(
                "{:?} get_or_create stream {} failed, error: {:?}",
                conn.trace_id(),
                stream_id,
                e
            );
            conn.close(true, e.to_wire(), b"")?;
            return Err(e);
        };

        match crate::stream::is_bidi(stream_id) {
            false => self.process_readable_uni_stream(conn, stream_id, polling),
            true => self.process_readable_request_stream(conn, stream_id, polling),
        }
    }


    fn process_finished_stream(&mut self, stream_id: u64) {
        if let Some(stream) = self.streams.get_mut(&stream_id) {
            if stream.state() == Http3StreamState::ReadFinished {
                return;
            }

            match stream.stream_type() {
                Some(Http3StreamType::Request) | Some(Http3StreamType::Push) => {
                    stream.mark_read_finished();
                    self.finished_streams.push_back(stream_id);
                }
                _ => (),
            };
        }
    }


    fn check_critical_stream_state(&mut self, conn: &mut Connection, stream_id: u64) -> Result<()> {








        if conn.stream_finished(stream_id) {
            error!("{:?} critical stream {} closed", conn.trace_id(), stream_id);

            conn.close(
                true,
                Http3Error::ClosedCriticalStream.to_wire(),
                b"closed critical stream",
            )?;

            return Err(Http3Error::ClosedCriticalStream);
        }

        Ok(())
    }


    fn process_critical_stream(
        &mut self,
        conn: &mut Connection,
        stream_id: u64,
    ) -> Result<(u64, Http3Event)> {
        self.check_critical_stream_state(conn, stream_id)?;

        if !conn.stream_readable(stream_id) {
            return Err(Http3Error::Done);
        }

        match self.process_readable_uni_stream(conn, stream_id, true) {
            Ok(ev) => return Ok(ev),
            Err(Http3Error::Done) => (),
            Err(e) => return Err(e),
        };

        self.check_critical_stream_state(conn, stream_id)?;

        Err(Http3Error::Done)
    }


    fn process_critical_streams(&mut self, conn: &mut Connection) -> Result<(u64, Http3Event)> {

        for &stream_id in &[
            self.peer_control_stream_id,
            self.peer_qpack_streams.encoder_stream_id,
            self.peer_qpack_streams.decoder_stream_id,
        ] {
            if let Some(s) = stream_id {
                match self.process_critical_stream(conn, s) {
                    Ok(ev) => return Ok(ev),

                    Err(Http3Error::Done) => (),
                    Err(e) => return Err(e),
                }
            }
        }

        Err(Http3Error::Done)
    }


    fn process_readable_streams(&mut self, conn: &mut Connection) -> Result<(u64, Http3Event)> {
        for stream_id in conn.stream_readable_iter() {
            trace!("{:?} stream {} readable", conn.trace_id(), stream_id);

            let ev = match self.process_readable_stream(conn, stream_id, true) {
                Ok(v) => Some(v),

                Err(Http3Error::Done) => None,

                Err(Http3Error::TransportError(crate::Error::StreamReset(e))) => {
                    return Ok((stream_id, Http3Event::Reset(e)))
                }
                Err(e) => return Err(e),
            };

            if conn.stream_finished(stream_id) {
                trace!("{:?} stream {} finished", conn.trace_id(), stream_id);
                self.process_finished_stream(stream_id);


                if let Some(stream) = self.streams.get_mut(&stream_id) {
                    if stream.write_finished() {
                        trace!("{:?} stream {} completed", conn.trace_id(), stream_id);
                        self.stream_destroy(stream_id);
                    }
                }
            }

            if let Some(ev) = ev {
                return Ok(ev);
            }
        }

        Err(Http3Error::Done)
    }











    pub fn poll(&mut self, conn: &mut Connection) -> Result<(u64, Http3Event)> {

        if conn.local_error().is_some() {
            return Err(Http3Error::Done);
        }


        if let Some(stream_id) = self.finished_streams.pop_front() {
            return Ok((stream_id, Http3Event::Finished));
        }


        match self.process_critical_streams(conn) {
            Ok(ev) => return Ok(ev),

            Err(Http3Error::Done) => (),
            Err(e) => return Err(e),
        }


        match self.process_readable_streams(conn) {
            Ok(ev) => return Ok(ev),

            Err(Http3Error::Done) => (),
            Err(e) => return Err(e),
        }




        if let Some(stream_id) = self.finished_streams.pop_front() {
            return Ok((stream_id, Http3Event::Finished));
        }

        Err(Http3Error::Done)
    }


    pub fn process_streams(&mut self, conn: &mut Connection) -> Result<()> {
        trace!("{:?} process streams", conn.trace_id());


        if self.handler.is_none() {
            return Ok(());
        }


        loop {
            match self.poll(conn) {
                Ok((stream_id, Http3Event::Headers { headers, fin })) => {
                    self.handler
                        .as_ref()
                        .unwrap()
                        .on_stream_headers(stream_id, &mut Http3Event::Headers { headers, fin });
                }

                Ok((stream_id, Http3Event::Data)) => {
                    self.handler.as_ref().unwrap().on_stream_data(stream_id);
                }

                Ok((stream_id, Http3Event::Finished)) => {
                    self.handler.as_ref().unwrap().on_stream_finished(stream_id);
                }

                Ok((stream_id, Http3Event::Reset(e))) => {
                    self.handler.as_ref().unwrap().on_stream_reset(stream_id, e);
                }

                Ok((stream_id, Http3Event::PriorityUpdate)) => {
                    self.handler
                        .as_ref()
                        .unwrap()
                        .on_stream_priority_update(stream_id);
                }

                Ok((stream_id, Http3Event::GoAway)) => {
                    self.handler.as_ref().unwrap().on_conn_goaway(stream_id);
                }

                Err(Http3Error::Done) => {
                    break;
                }

                Err(e) => {
                    error!("{:?} process HTTP/3 streams error {:?}", conn.trace_id(), e);
                    return Err(e);
                }
            }
        }

        Ok(())
    }
}


struct Http3Settings {
    pub max_field_section_size: Option<u64>,
    pub qpack_max_table_capacity: Option<u64>,
    pub qpack_blocked_streams: Option<u64>,
    pub connect_protocol_enabled: Option<u64>,
    pub raw: Option<Vec<(u64, u64)>>,
}


struct QpackStreams {
    pub encoder_stream_id: Option<u64>,
    pub decoder_stream_id: Option<u64>,
}


#[derive(Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Http3Priority {
    pub urgency: u8,
    pub incremental: bool,
}

impl Default for Http3Priority {

    fn default() -> Self {
        Http3Priority {
            urgency: PRIORITY_URGENCY_DEFAULT,
            incremental: PRIORITY_INCREMENTAL_DEFAULT,
        }
    }
}

impl Http3Priority {

    pub const fn new(urgency: u8, incremental: bool) -> Self {
        Http3Priority {
            urgency,
            incremental,
        }
    }


    fn subject_to_bound(&self) -> u8 {
        self.urgency
            .clamp(PRIORITY_URGENCY_LOWER_BOUND, PRIORITY_URGENCY_UPPER_BOUND)
    }


    fn map_to_quic(&self) -> u8 {
        self.subject_to_bound() + PRIORITY_URGENCY_OFFSET
    }
}

impl TryFrom<&[u8]> for Http3Priority {
    type Error = crate::h3::Http3Error;


    fn try_from(value: &[u8]) -> std::result::Result<Self, Self::Error> {
        let dict = match sfv::Parser::parse_dictionary(value) {
            Ok(v) => v,
            Err(_) => return Err(Http3Error::Done),
        };

        let urgency = match dict.get("u") {
            Some(sfv::ListEntry::Item(item)) => match item.bare_item.as_int() {
                Some(v) => {
                    if (PRIORITY_URGENCY_LOWER_BOUND as i64..=PRIORITY_URGENCY_UPPER_BOUND as i64)
                        .contains(&v)
                    {
                        v as u8
                    } else {
                        PRIORITY_URGENCY_UPPER_BOUND
                    }
                }

                None => return Err(Http3Error::Done),
            },


            Some(sfv::ListEntry::InnerList(_)) => return Err(Http3Error::Done),


            None => PRIORITY_URGENCY_DEFAULT,
        };

        let incremental = match dict.get("i") {

            Some(sfv::ListEntry::Item(item)) => item.bare_item.as_bool().ok_or(Http3Error::Done)?,


            Some(sfv::ListEntry::InnerList(_)) => return Err(Http3Error::Done),


            None => PRIORITY_INCREMENTAL_DEFAULT,
        };

        Ok(Http3Priority::new(urgency, incremental))
    }
}

#[doc(hidden)]
#[cfg(test)]
mod tests {
    use super::*;
    use crate::connection;
    use crate::Config;
    use crate::Error;
    use crate::TlsConfig;
    use bytes::Buf;

    pub struct Session {
        pub pair: connection::tests::TestPair,
        pub client: Http3Connection,
        pub server: Http3Connection,
    }

    impl Session {

        fn new() -> Result<Session> {
            let mut client_config = Session::new_test_config(false).unwrap();
            let mut server_config = Session::new_test_config(true).unwrap();

            let h3_config: Http3Config = Http3Config::new()?;

            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
        }


        fn new_with_test_config(
            client_config: &mut Config,
            server_config: &mut Config,
            h3_config: &Http3Config,
        ) -> Result<Session> {

            let mut pair = connection::tests::TestPair::new(client_config, server_config)?;


            pair.handshake()?;


            let (client, server) = Session::http3_conn_pair_new(&mut pair, h3_config)?;

            Ok(Session {
                pair,
                client,
                server,
            })
        }


        fn new_test_config(is_server: bool) -> Result<Config> {
            let mut conf = Config::new()?;
            conf.set_initial_max_data(1500);
            conf.set_initial_max_stream_data_bidi_local(150);
            conf.set_initial_max_stream_data_bidi_remote(150);
            conf.set_initial_max_stream_data_uni(150);
            conf.set_initial_max_streams_bidi(5);
            conf.set_initial_max_streams_uni(5);
            conf.set_max_connection_window(1024 * 1024 * 3);
            conf.set_max_stream_window(1024 * 1024 * 1);
            conf.set_max_concurrent_conns(100);
            conf.enable_pacing(false);

            let application_protos = vec![b"h3".to_vec()];
            let tls_config = if !is_server {
                TlsConfig::new_client_config(application_protos, true)?
            } else {
                let mut tls_config = TlsConfig::new_server_config(
                    "src/tls/testdata/cert.crt",
                    "src/tls/testdata/cert.key",
                    application_protos,
                    true,
                )?;
                tls_config.set_ticket_key(&vec![0x73; 48])?;
                tls_config
            };
            conf.set_tls_config(tls_config);

            Ok(conf)
        }


        fn http3_conn_pair_new(
            pair: &mut connection::tests::TestPair,
            config: &Http3Config,
        ) -> Result<(Http3Connection, Http3Connection)> {
            let mut client = Http3Connection::new_with_quic_conn(&mut pair.client, config)?;
            let mut server = Http3Connection::new_with_quic_conn(&mut pair.server, config)?;

            pair.move_forward().ok();


            while client.poll(&mut pair.client).is_ok() {

            }
            while server.poll(&mut pair.server).is_ok() {

            }

            Ok((client, server))
        }


        fn move_forward(&mut self) -> crate::Result<()> {
            self.pair.move_forward()
        }

        fn client_poll(&mut self) -> Result<(u64, Http3Event)> {
            self.client.poll(&mut self.pair.client)
        }

        fn server_poll(&mut self) -> Result<(u64, Http3Event)> {
            self.server.poll(&mut self.pair.server)
        }


        fn default_request_headers() -> Vec<Header> {
            vec![
                Header::new(b":method", b"GET"),
                Header::new(b":scheme", b"https"),
                Header::new(b":authority", b"example.org"),
                Header::new(b":path", b"/quic.html"),
                Header::new(b"user-agent", b"quicent"),
                Header::new(b"author", b"geek"),
            ]
        }


        fn default_response_headers() -> Vec<Header> {
            vec![
                Header::new(b":status", b"200"),
                Header::new(b"server", b"quicent"),
            ]
        }


        fn calculate_headers_frame_size<T: NameValue>(
            h3_conn: &mut Http3Connection,
            headers: &[T],
        ) -> Result<usize> {
            let mut d = [0; 10];
            let mut b = &mut d[..];

            let header_block = h3_conn.encode_header_fields(&headers).unwrap();

            let header_block_len = header_block.len();
            let mut frame_header_len = b.write_varint(frame::HEADERS_FRAME_TYPE)?;
            frame_header_len += b.write_varint(header_block_len as u64)?;

            Ok(frame_header_len + header_block_len)
        }




        pub fn send_request(&mut self, fin: bool) -> Result<(u64, Vec<Header>)> {
            let req_headers = Session::default_request_headers();


            let stream_id = self.client.stream_new(&mut self.pair.client)?;

            self.client
                .send_headers(&mut self.pair.client, stream_id, &req_headers, fin)?;


            self.move_forward().ok();

            Ok((stream_id, req_headers))
        }



        pub fn send_request_with_custom_headers<T: NameValue>(
            &mut self,
            headers: &[T],
            fin: bool,
        ) -> Result<u64> {

            let stream_id = self.client.stream_new(&mut self.pair.client)?;

            self.client
                .send_headers(&mut self.pair.client, stream_id, headers, fin)?;


            self.move_forward().ok();

            Ok(stream_id)
        }




        pub fn send_response(&mut self, stream_id: u64, fin: bool) -> Result<Vec<Header>> {
            let resp_headers = Session::default_response_headers();



            self.server.stream_set_priority(
                &mut self.pair.server,
                stream_id,
                &Http3Priority::default(),
            )?;


            self.server
                .send_headers(&mut self.pair.server, stream_id, &resp_headers, fin)?;


            self.move_forward().ok();

            Ok(resp_headers)
        }




        pub fn client_send_body(&mut self, stream: u64, fin: bool) -> Result<Bytes> {
            let mut body = Bytes::from("Quic Century");


            let sent = self
                .client
                .send_body(&mut self.pair.client, stream, body.clone(), fin)?;


            self.move_forward().ok();

            body.truncate(sent);
            Ok(body)
        }




        pub fn client_recv_body(&mut self, stream: u64, buf: &mut [u8]) -> Result<usize> {
            self.client.recv_body(&mut self.pair.client, stream, buf)
        }




        pub fn server_send_body(&mut self, stream: u64, fin: bool) -> Result<Bytes> {
            let mut body = Bytes::from("WeQuicTogether");


            let sent = self
                .server
                .send_body(&mut self.pair.server, stream, body.clone(), fin)?;


            self.move_forward().ok();

            body.truncate(sent);
            Ok(body)
        }




        pub fn server_recv_body(&mut self, stream: u64, buf: &mut [u8]) -> Result<usize> {
            self.server.recv_body(&mut self.pair.server, stream, buf)
        }


        pub fn client_send_frame(
            &mut self,
            stream_id: u64,
            frame: frame::Http3Frame,
            fin: bool,
        ) -> Result<()> {
            let mut bytes = BytesMut::zeroed(65535);
            let len = frame.encode(bytes.as_mut()).unwrap();
            bytes.truncate(len);

            self.pair
                .client
                .stream_write(stream_id, bytes.freeze(), fin)?;

            self.move_forward().ok();

            Ok(())
        }


        pub fn server_send_frame(
            &mut self,
            stream_id: u64,
            frame: frame::Http3Frame,
            fin: bool,
        ) -> Result<()> {
            let mut bytes = BytesMut::zeroed(65535);
            let len = frame.encode(bytes.as_mut()).unwrap();
            bytes.truncate(len);

            self.pair
                .server
                .stream_write(stream_id, bytes.freeze(), fin)?;

            self.move_forward().ok();

            Ok(())
        }


        pub fn client_send_custom_stream_data(
            &mut self,
            stream_id: u64,
            data: Bytes,
            fin: bool,
        ) -> Result<()> {
            self.pair.client.stream_write(stream_id, data, fin)?;

            self.move_forward().ok();

            Ok(())
        }


        pub fn server_send_custom_stream_data(
            &mut self,
            stream_id: u64,
            data: Bytes,
            fin: bool,
        ) -> Result<()> {
            self.pair.server.stream_write(stream_id, data, fin)?;

            self.move_forward().ok();

            Ok(())
        }
    }

    struct TestHttp3Handler {
        headers: Option<Http3Event>,
        data: Option<Bytes>,
    }

    impl Http3Handler for TestHttp3Handler {
        fn on_stream_headers(&self, stream_id: u64, ev: &mut Http3Event) {
            trace!("on_stream_headers stream_id={}", stream_id);

            match ev {
                Http3Event::Headers { headers, .. } => {
                    for h in headers {
                        trace!("{} recv header: {:?}", stream_id, h);
                    }

                    assert_eq!(ev, &self.headers.clone().unwrap());
                }

                _ => unreachable!(),
            }
        }

        fn on_stream_data(&self, stream_id: u64) {
            trace!("on_stream_data stream_id={}", stream_id);
        }

        fn on_stream_finished(&self, stream_id: u64) {
            trace!("on_stream_finished stream_id={}", stream_id);
        }

        fn on_stream_reset(&self, stream_id: u64, error_code: u64) {
            trace!(
                "on_stream_reset stream_id={}, error_code={}",
                stream_id,
                error_code
            );
        }

        fn on_stream_priority_update(&self, stream_id: u64) {
            trace!("on_stream_priority_update stream_id={}", stream_id);
        }

        fn on_conn_goaway(&self, stream_id: u64) {
            trace!("on_conn_goaway stream_id={}", stream_id);
        }
    }

    #[test]
    fn http3_conn_new() {
        let h3_config = Http3Config::new().unwrap();
        let h3_client = Http3Connection::new(&h3_config, false).unwrap();
        let h3_server = Http3Connection::new(&h3_config, true).unwrap();

        assert_eq!(h3_client.next_uni_stream_id, 2);
        assert_eq!(h3_client.next_request_stream_id, 0);
        assert_eq!(h3_client.max_push_id, None);

        assert_eq!(h3_server.next_uni_stream_id, 3);
    }

    #[test]
    fn http3_client_create_conn_early() {
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();


        let mut pair =
            connection::tests::TestPair::new(&mut client_config, &mut server_config).unwrap();
        let h3_config = Http3Config::new().unwrap();


        assert_eq!(
            Http3Connection::new_with_quic_conn(&mut pair.client, &h3_config).err(),
            Some(Http3Error::InternalError)
        );


        pair.handshake().unwrap();


        assert!(Http3Connection::new_with_quic_conn(&mut pair.client, &h3_config).is_ok());
    }

    #[test]
    fn get_or_create() {
        let h3_config = Http3Config::new().unwrap();
        let mut h3_conn = Http3Connection::new(&h3_config, false).unwrap();

        let stream = h3_conn.get_or_create(0, true).unwrap();
        assert!(!stream.priority_initialized());


        assert_eq!(
            h3_conn.get_or_create(4, false).err(),
            Some(Http3Error::StreamCreationError)
        );
    }

    #[test]
    fn update_next_stream_id() {
        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();
        let mut h3_server = Http3Connection::new(&h3_config, true).unwrap();


        assert_eq!(h3_client.next_request_stream_id, 0);
        assert_eq!(h3_client.next_uni_stream_id, 2);

        assert!(h3_client.update_next_request_stream_id().is_ok());
        h3_client.next_request_stream_id = (1 << 62) - 4;
        assert!(h3_client.update_next_request_stream_id().is_ok());
        assert_eq!(h3_client.next_request_stream_id, 1 << 62);
        assert_eq!(
            h3_client.update_next_request_stream_id(),
            Err(Http3Error::IdError)
        );

        assert!(h3_client.update_next_uni_stream_id().is_ok());
        h3_client.next_uni_stream_id = (1 << 62) - 2;
        assert!(h3_client.update_next_uni_stream_id().is_ok());
        assert_eq!(h3_client.next_uni_stream_id, (1 << 62) + 2);
        assert_eq!(
            h3_client.update_next_uni_stream_id(),
            Err(Http3Error::IdError)
        );


        assert_eq!(h3_server.next_uni_stream_id, 3);
        assert!(h3_server.update_next_uni_stream_id().is_ok());
        h3_server.next_uni_stream_id = (1 << 62) - 1;
        assert!(h3_server.update_next_uni_stream_id().is_ok());
        assert_eq!(h3_server.next_uni_stream_id, (1 << 62) + 3);
        assert_eq!(
            h3_server.update_next_uni_stream_id(),
            Err(Http3Error::IdError)
        );
    }


    #[test]
    fn request_and_response_without_body() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn request_without_body_response_one_data_frame() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, false).unwrap();

        let body = s.server_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };


        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));


        let mut recv_buf = vec![0; body.len()];
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.client_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
        assert_eq!(recv_buf, body);


        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn request_without_body_and_response_multi_data_frames() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, false).unwrap();

        let total_data_frames = 5;

        for _ in 0..total_data_frames - 1 {
            s.server_send_body(stream_id, false).unwrap();
        }


        let body = s.server_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));

        let mut recv_buf = vec![0; body.len()];
        for _ in 0..total_data_frames {
            assert_eq!(s.client_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
            assert_eq!(recv_buf, body);
        }

        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn request_with_one_data_frame_response_without_body() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let body = s.client_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        let mut recv_buf = vec![0; body.len()];

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.server_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
        assert_eq!(recv_buf, body);
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
    }


    #[test]
    fn request_with_one_data_frame_response_with_one_data_frame() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let req_body = s.client_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        let mut recv_buf = vec![0; req_body.len()];

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(
            s.server_recv_body(stream_id, &mut recv_buf),
            Ok(req_body.len())
        );
        assert_eq!(recv_buf, req_body);
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, false).unwrap();

        let resp_body = s.server_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));

        let mut recv_buf = vec![0; resp_body.len()];
        assert_eq!(
            s.client_recv_body(stream_id, &mut recv_buf),
            Ok(resp_body.len())
        );
        assert_eq!(recv_buf, resp_body);

        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn request_with_multi_data_frames_response_without_body() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let total_data_frames = 5;

        for _ in 0..total_data_frames - 1 {
            s.client_send_body(stream_id, false).unwrap();
        }


        let body = s.client_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        let mut recv_buf = vec![0; body.len()];

        for _ in 0..total_data_frames {
            assert_eq!(s.server_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
            assert_eq!(recv_buf, body);
        }

        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
    }


    #[test]
    fn request_with_multi_data_frames_response_with_multi_data_frames() {
        let mut s = Session::new().unwrap();

        let total_data_frames = 5;


        let (stream_id, req_headers) = s.send_request(false).unwrap();


        for _ in 0..total_data_frames - 1 {
            s.client_send_body(stream_id, false).unwrap();
        }


        let body = s.client_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        let mut recv_buf = vec![0; body.len()];

        for _ in 0..total_data_frames {
            assert_eq!(s.server_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
            assert_eq!(recv_buf, body);
        }

        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, false).unwrap();


        for _ in 0..total_data_frames - 1 {
            s.server_send_body(stream_id, false).unwrap();
        }


        let body = s.server_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));

        let mut recv_buf = vec![0; body.len()];
        for _ in 0..total_data_frames {
            assert_eq!(s.client_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
            assert_eq!(recv_buf, body);
        }

        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn multi_requests_with_multi_data_frames_and_response_multi_data_frames() {
        let mut s = Session::new().unwrap();

        let total_requests = 5;

        let mut reqs = Vec::new();


        for i in 0..total_requests {
            let (stream_id, req) = s.send_request(false).unwrap();
            assert_eq!(stream_id, i * 4);
            reqs.push(req);
        }


        let req_body = s.client_send_body(0, false).unwrap();
        for i in 1..total_requests {
            s.client_send_body(i * 4, false).unwrap();
        }


        for i in (0..total_requests).rev() {
            s.client_send_body(i * 4, true).unwrap();
        }

        let mut recv_buf = vec![0; req_body.len()];

        for _ in 0..reqs.len() {
            let (stream_id, ev) = s.server_poll().unwrap();
            let headers_event = Http3Event::Headers {
                headers: reqs[(stream_id / 4) as usize].clone(),
                fin: false,
            };
            assert_eq!(ev, headers_event);
            assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
            assert_eq!(
                s.server_recv_body(stream_id, &mut recv_buf),
                Ok(req_body.len())
            );
            assert_eq!(recv_buf, req_body);
            assert_eq!(s.client_poll(), Err(Http3Error::Done));

            assert_eq!(
                s.server_recv_body(stream_id, &mut recv_buf),
                Ok(req_body.len())
            );
            assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        }

        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        let mut resps = Vec::new();


        for i in 0..total_requests {
            let resp = s.send_response(i * 4, false).unwrap();
            resps.push(resp);
        }


        let resp_body = s.server_send_body(0, false).unwrap();
        for i in 1..total_requests {
            s.server_send_body(i * 4, false).unwrap();
        }


        for i in (0..total_requests).rev() {
            s.server_send_body(i * 4, true).unwrap();
        }

        let mut recv_buf = vec![0; resp_body.len()];

        for _ in 0..resps.len() {
            let (stream_id, ev) = s.client_poll().unwrap();
            let headers_event = Http3Event::Headers {
                headers: resps[(stream_id / 4) as usize].clone(),
                fin: false,
            };
            assert_eq!(ev, headers_event);

            assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
            assert_eq!(
                s.client_recv_body(stream_id, &mut recv_buf),
                Ok(resp_body.len())
            );
            assert_eq!(recv_buf, resp_body);
            assert_eq!(s.server_poll(), Err(Http3Error::Done));

            assert_eq!(
                s.client_recv_body(stream_id, &mut recv_buf),
                Ok(resp_body.len())
            );
            assert_eq!(recv_buf, resp_body);
            assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        }

        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }



    #[test]
    fn request_without_body_response_one_data_frame_and_an_empty_fin() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, false).unwrap();

        let body = s.server_send_body(stream_id, false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };

        let mut recv_buf = vec![0; body.len()];

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.client_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
        assert_eq!(recv_buf, body);


        assert_eq!(
            s.pair.server.stream_write(stream_id, Bytes::new(), true),
            Ok(0)
        );

        s.move_forward().ok();

        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn send_body_with_empty_data_block() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };


        assert_eq!(
            s.client
                .send_body(&mut s.pair.client, stream_id, Bytes::new(), false),
            Err(Http3Error::Done)
        );

        assert_eq!(
            s.client
                .send_body(&mut s.pair.client, stream_id, Bytes::new(), true),
            Ok(0)
        );

        s.move_forward().unwrap();

        let mut recv_buf = vec![0; 10];


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));

        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(
            s.server_recv_body(stream_id, &mut recv_buf),
            Err(Http3Error::Done)
        );

        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };


        assert_eq!(
            s.server
                .send_body(&mut s.pair.server, stream_id, Bytes::new(), false),
            Err(Http3Error::Done)
        );

        assert_eq!(
            s.server
                .send_body(&mut s.pair.server, stream_id, Bytes::new(), true),
            Ok(0)
        );

        s.move_forward().unwrap();


        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));

        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(
            s.client_recv_body(stream_id, &mut recv_buf),
            Err(Http3Error::Done)
        );

        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_request_blocked_by_conn_flow_control() {

        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_frame_size =
            Session::calculate_headers_frame_size(&mut h3_client, &req_headers).unwrap();
        assert_eq!(headers_frame_size, 44);

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();
        server_config.set_initial_max_data(2 * headers_frame_size as u64 - 1);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, true),
            Ok(0)
        );


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, true),
            Err(Http3Error::StreamBlocked)
        );


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((0, headers_event)));
        assert_eq!(s.server_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        s.move_forward().unwrap();


        assert_eq!(
            s.client
                .send_body(&mut s.pair.client, 4, Bytes::new(), true),
            Err(Http3Error::NoError)
        );

        s.move_forward().unwrap();


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((4, headers_event)));
        assert_eq!(s.server_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(0, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((0, headers_event)));
        assert_eq!(s.client_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(4, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((4, headers_event)));
        assert_eq!(s.client_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_multi_requests_blocked_by_conn_flow_control() {

        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_frame_size =
            Session::calculate_headers_frame_size(&mut h3_client, &req_headers).unwrap();
        assert_eq!(headers_frame_size, 44);

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();
        server_config.set_initial_max_data(2 * headers_frame_size as u64 - 1);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();



        for (_stream_id, err) in [
            (0, Ok(0)),
            (4, Err(Http3Error::StreamBlocked)),
            (8, Err(Http3Error::StreamBlocked)),
        ] {
            assert_eq!(s.send_request_with_custom_headers(&req_headers, true), err);
        }


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((0, headers_event)));
        assert_eq!(s.server_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        s.move_forward().unwrap();


        for stream_id in [8, 4] {

            assert_eq!(
                s.client
                    .send_body(&mut s.pair.client, stream_id, Bytes::new(), true),
                Err(Http3Error::NoError)
            );

            s.move_forward().unwrap();


            let headers_event = Http3Event::Headers {
                headers: req_headers.clone(),
                fin: true,
            };

            assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
            assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
            assert_eq!(s.server_poll(), Err(Http3Error::Done));


            s.move_forward().unwrap();
        }


        for stream_id in [0, 4, 8] {
            let resp_headers = s.send_response(stream_id, true).unwrap();
            let headers_event = Http3Event::Headers {
                headers: resp_headers,
                fin: true,
            };
            assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
            assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
            assert_eq!(s.client_poll(), Err(Http3Error::Done));
        }
    }




    #[test]
    fn client_send_request_blocked_by_conn_flow_control_and_try_by_send_headers() {

        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_frame_size =
            Session::calculate_headers_frame_size(&mut h3_client, &req_headers).unwrap();
        assert_eq!(headers_frame_size, 44);

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();
        server_config.set_initial_max_data(2 * headers_frame_size as u64 - 1);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, true),
            Ok(0)
        );


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, true),
            Err(Http3Error::StreamBlocked)
        );


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((0, headers_event)));
        assert_eq!(s.server_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        s.move_forward().unwrap();


        s.client
            .send_headers(&mut s.pair.client, 4, &req_headers, true)
            .unwrap();
        assert_eq!(
            s.client.streams.get_mut(&4).unwrap().has_header_block(),
            false
        );

        s.move_forward().unwrap();


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((4, headers_event)));
        assert_eq!(s.server_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(0, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((0, headers_event)));
        assert_eq!(s.client_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(4, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((4, headers_event)));
        assert_eq!(s.client_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_request_and_empty_fin_blocked_by_conn_flow_control() {

        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_frame_size =
            Session::calculate_headers_frame_size(&mut h3_client, &req_headers).unwrap();
        assert_eq!(headers_frame_size, 44);

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();
        server_config.set_initial_max_data(2 * headers_frame_size as u64 - 1);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, true),
            Ok(0)
        );


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, false),
            Err(Http3Error::StreamBlocked)
        );


        assert_eq!(
            s.client
                .send_body(&mut s.pair.client, 4, Bytes::new(), true),
            Err(Http3Error::StreamBlocked)
        );

        s.move_forward().unwrap();


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((0, headers_event)));
        assert_eq!(s.server_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        s.move_forward().unwrap();


        assert_eq!(
            s.client
                .send_body(&mut s.pair.client, 4, Bytes::new(), true),
            Err(Http3Error::NoError)
        );

        s.move_forward().unwrap();


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((4, headers_event)));
        assert_eq!(s.server_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(0, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((0, headers_event)));
        assert_eq!(s.client_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
        let resp_headers = s.send_response(4, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((4, headers_event)));
        assert_eq!(s.client_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_request_with_body_blocked_by_conn_flow_control() {

        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_frame_size =
            Session::calculate_headers_frame_size(&mut h3_client, &req_headers).unwrap();
        assert_eq!(headers_frame_size, 44);

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();
        server_config.set_initial_max_data(2 * headers_frame_size as u64 - 1);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, true),
            Ok(0)
        );


        assert_eq!(
            s.send_request_with_custom_headers(&req_headers, false),
            Err(Http3Error::StreamBlocked)
        );
        assert_eq!(s.client_send_body(4, true), Err(Http3Error::StreamBlocked));


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };
        assert_eq!(s.server_poll(), Ok((0, headers_event)));
        assert_eq!(s.server_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        s.move_forward().unwrap();



        assert_eq!(s.client_send_body(4, true), Err(Http3Error::NoError));

        s.move_forward().unwrap();


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: false,
        };
        assert_eq!(s.server_poll(), Ok((4, headers_event)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let body = s.client_send_body(4, true).unwrap();
        assert_eq!(s.server_poll(), Ok((4, Http3Event::Data)));
        let mut recv_buf = vec![0; body.len() + 10];
        assert_eq!(s.server_recv_body(4, &mut recv_buf), Ok(body.len()));
        assert_eq!(s.server_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(0, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((0, headers_event)));
        assert_eq!(s.client_poll(), Ok((0, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(4, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((4, headers_event)));
        assert_eq!(s.client_poll(), Ok((4, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_request_with_entire_body_blocked_by_conn_flow_control() {

        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_frame_size =
            Session::calculate_headers_frame_size(&mut h3_client, &req_headers).unwrap();
        assert_eq!(headers_frame_size, 44);

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();



        server_config.set_initial_max_data(headers_frame_size as u64 + 5 + 1);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();
        assert_eq!(s.client_send_body(stream_id, true), Err(Http3Error::Done));


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: false,
        };
        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        s.move_forward().unwrap();



        let body = s.client_send_body(stream_id, true).unwrap();

        s.move_forward().unwrap();


        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        let mut recv_buf = vec![0; body.len()];
        assert_eq!(s.server_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_request_but_body_truncated_by_conn_flow_control() {

        let h3_config = Http3Config::new().unwrap();
        let mut h3_client = Http3Connection::new(&h3_config, false).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_frame_size =
            Session::calculate_headers_frame_size(&mut h3_client, &req_headers).unwrap();
        assert_eq!(headers_frame_size, 44);

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();

        server_config.set_initial_max_data(headers_frame_size as u64 + 10);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let body = s.client_send_body(stream_id, true).unwrap();


        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: false,
        };
        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        let mut recv_buf = vec![0; body.len()];
        assert_eq!(s.server_recv_body(stream_id, &mut recv_buf), Ok(body.len()));

        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        s.move_forward().unwrap();



        let body = s.client_send_body(stream_id, true).unwrap();

        s.move_forward().unwrap();


        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        let mut recv_buf = vec![0; body.len()];
        assert_eq!(s.server_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };
        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_goaway_blocked_by_conn_flow_control() {
        let h3_config = Http3Config::new().unwrap();
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();



        server_config.set_initial_max_data(5 + 2);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();

        assert_eq!(
            s.client.send_goaway(&mut s.pair.client, 1),
            Err(Http3Error::StreamBlocked)
        );

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }



    #[test]
    fn request_without_body_response_without_body_but_with_reserved_frame() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        let resp_headers = s.send_response(stream_id, false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };


        let mut bytes = BytesMut::zeroed(10);
        let mut b = bytes.as_mut();

        let reserved_frame_type = 31 * 148_764_065_110_560_899 + 33;
        let reserved_frame_payload = Bytes::from_static(b"QuicCentury");
        let reserved_frame_payload_len = reserved_frame_payload.len() as u64;

        let mut len = b.write_varint(reserved_frame_type).unwrap();
        len += b.write_varint(reserved_frame_payload_len).unwrap();
        bytes.truncate(len);


        s.pair
            .server
            .stream_write(stream_id, bytes.freeze(), false)
            .unwrap();

        s.pair
            .server
            .stream_write(stream_id, reserved_frame_payload, true)
            .unwrap();

        s.move_forward().ok();

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }



    #[test]
    fn server_send_body_before_headers() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));


        assert_eq!(
            s.server_send_body(stream_id, true),
            Err(Http3Error::FrameUnexpected)
        );

        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_bad_encode_header_block() {
        let mut s = Session::new().unwrap();

        let field_section = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];


        assert!(s
            .client_send_frame(0, frame::Http3Frame::Headers { field_section }, true)
            .is_ok());

        assert_eq!(s.server_poll(), Err(Http3Error::QpackDecompressionFailed));
    }


    #[test]
    fn client_send_large_headers() {
        let mut h3_config: Http3Config = Http3Config::new().unwrap();
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_size = req_headers.iter().fold(0, |header_size, h| {
            header_size + h.value().len() + h.name().len() + 32
        });

        h3_config.set_max_field_section_size((headers_size - 1) as u64);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();

        assert_eq!(s.send_request(true), Err(Http3Error::ExcessiveLoad));
    }


    #[test]
    fn client_send_headers_frame_with_large_headers() {
        let mut h3_config: Http3Config = Http3Config::new().unwrap();
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();

        let req_headers = Session::default_request_headers();
        let headers_size = req_headers.iter().fold(0, |header_size, h| {
            header_size + h.value().len() + h.name().len() + 32
        });

        h3_config.set_max_field_section_size((headers_size - 1) as u64);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();

        let mut field_section = vec![0; headers_size];
        let field_section_size = s
            .client
            .qpack_encoder
            .encode(&req_headers, &mut field_section)
            .unwrap();
        field_section.truncate(field_section_size);

        assert!(s
            .client_send_frame(0, frame::Http3Frame::Headers { field_section }, true)
            .is_ok());

        assert_eq!(
            s.server_poll().err(),
            Some(Http3Error::QpackDecompressionFailed)
        );
    }


    #[test]
    fn server_send_headers_frame_with_large_headers() {
        let mut h3_config: Http3Config = Http3Config::new().unwrap();
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();


        let resp_headers = vec![
            Header::new(b":status", b"200"),
            Header::new(b"server", b"quicent"),
            Header::new(b"quic", b"century"),
            Header::new(b"we", b"quic"),
            Header::new(b"xxxxxx", b"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"),
            Header::new(b"yyyyyy", b"yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy"),
            Header::new(b"zzzzzz", b"zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"),
        ];

        let headers_size = resp_headers.iter().fold(0, |header_size, h| {
            header_size + h.value().len() + h.name().len() + 32
        });

        h3_config.set_max_field_section_size((headers_size - 1) as u64);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));

        let mut field_section = vec![0; headers_size];
        let field_section_size = s
            .client
            .qpack_encoder
            .encode(&resp_headers, &mut field_section)
            .unwrap();
        field_section.truncate(field_section_size);

        assert!(s
            .server_send_frame(0, frame::Http3Frame::Headers { field_section }, true)
            .is_ok());

        assert_eq!(
            s.client_poll().err(),
            Some(Http3Error::QpackDecompressionFailed)
        );
    }


    #[test]
    fn client_shutdown_write_before_server_consume_any_quic_buffer_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, _req_headers) = s.send_request(false).unwrap();


        let error_code = 7;
        assert_eq!(
            s.pair
                .client
                .stream_shutdown(stream_id, crate::Shutdown::Write, error_code),
            Ok(())
        );

        s.pair.move_forward().ok();


        assert_eq!(
            s.server_poll(),
            Ok((stream_id, Http3Event::Reset(error_code)))
        );
        assert!(!s.pair.server.stream_readable(stream_id));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let (stream_id, _req_headers) = s.send_request(true).unwrap();


        assert_eq!(
            s.pair
                .client
                .stream_shutdown(stream_id, crate::Shutdown::Write, error_code),
            Ok(())
        );

        s.pair.move_forward().ok();


        assert_eq!(
            s.server_poll(),
            Ok((stream_id, Http3Event::Reset(error_code)))
        );
        assert!(!s.pair.server.stream_readable(stream_id));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }






    #[test]
    fn client_shutdown_write_before_server_consume_all_quic_buffer_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let req_body = s.client_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        let mut recv_buf = vec![0; req_body.len() - 1];

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(
            s.server_recv_body(stream_id, &mut recv_buf),
            Ok(req_body.len() - 1)
        );
        assert_eq!(recv_buf, req_body[..(req_body.len() - 1)]);
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let error_code = 7;
        assert_eq!(
            s.pair
                .client
                .stream_shutdown(stream_id, crate::Shutdown::Write, error_code),
            Ok(())
        );

        s.pair.move_forward().ok();




        assert_eq!(
            s.server_recv_body(stream_id, &mut recv_buf),
            Err(Http3Error::TransportError(crate::Error::StreamReset(
                error_code
            )))
        );
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn server_shutdown_write_before_client_consume_any_quic_buffer_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        s.send_response(stream_id, false).unwrap();


        let error_code = 7;
        assert_eq!(
            s.pair
                .server
                .stream_shutdown(stream_id, crate::Shutdown::Write, error_code),
            Ok(())
        );

        s.pair.move_forward().ok();


        assert_eq!(
            s.client_poll(),
            Ok((stream_id, Http3Event::Reset(error_code)))
        );
        assert!(!s.pair.server.stream_readable(stream_id));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        s.send_response(stream_id, true).unwrap();



        let error_code = 7;
        assert_eq!(
            s.pair
                .server
                .stream_shutdown(stream_id, crate::Shutdown::Write, error_code),
            Err(Error::Done)
        );


        let error_code = 42;
        let frame = [crate::frame::Frame::ResetStream {
            stream_id,
            error_code,
            final_size: 13,
        }];


        s.pair
            .build_packet_and_send(crate::packet::PacketType::OneRTT, &frame, true)
            .unwrap();

        s.pair.move_forward().ok();


        assert_eq!(
            s.client_poll(),
            Ok((stream_id, Http3Event::Reset(error_code)))
        );
        assert!(!s.pair.server.stream_readable(stream_id));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }







    #[test]
    fn server_shutdown_write_before_client_consume_all_quic_buffer_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, false).unwrap();

        let body = s.server_send_body(stream_id, false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };


        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));


        let mut recv_buf = vec![0; body.len() - 1];
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(
            s.client_recv_body(stream_id, &mut recv_buf),
            Ok(body.len() - 1)
        );
        assert_eq!(recv_buf, body[..(body.len() - 1)]);


        let error_code = 7;
        assert_eq!(
            s.pair
                .server
                .stream_shutdown(stream_id, crate::Shutdown::Write, error_code),
            Ok(())
        );

        s.pair.move_forward().ok();




        assert_eq!(
            s.client_recv_body(stream_id, &mut recv_buf),
            Err(Http3Error::TransportError(crate::Error::StreamReset(
                error_code
            )))
        );
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_request_and_reset_stream_before_write_finished() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let req_body = s.client_send_body(stream_id, false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        let mut recv_buf = vec![0; req_body.len()];

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(
            s.server_recv_body(stream_id, &mut recv_buf),
            Ok(req_body.len())
        );
        assert_eq!(recv_buf, req_body);
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));


        let error_code = 42;
        let frame = [crate::frame::Frame::ResetStream {
            stream_id,
            error_code,
            final_size: 128,
        }];


        s.pair
            .build_packet_and_send(crate::packet::PacketType::OneRTT, &frame, false)
            .unwrap();


        assert_eq!(
            s.server_poll(),
            Ok((stream_id, Http3Event::Reset(error_code)))
        );
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        s.pair
            .build_packet_and_send(crate::packet::PacketType::OneRTT, &frame, false)
            .unwrap();
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_request_headers_and_reset_stream_before_write_finished() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));


        let error_code = 42;
        let frame = [crate::frame::Frame::ResetStream {
            stream_id,
            error_code,
            final_size: 128,
        }];


        s.pair
            .build_packet_and_send(crate::packet::PacketType::OneRTT, &frame, false)
            .unwrap();


        assert_eq!(
            s.server_poll(),
            Ok((stream_id, Http3Event::Reset(error_code)))
        );
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        s.pair
            .build_packet_and_send(crate::packet::PacketType::OneRTT, &frame, false)
            .unwrap();
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn server_send_response_on_closed_request_stream() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        s.send_response(stream_id, true).unwrap();


        assert_eq!(
            s.send_response(stream_id, true),
            Err(Http3Error::FrameUnexpected)
        );
    }


    #[test]
    fn send_body_on_unexpected_stream() {
        let mut s = Session::new().unwrap();

        for &stream_id in &[
            s.client.local_control_stream_id,
            s.client.local_qpack_streams.encoder_stream_id,
            s.client.local_qpack_streams.decoder_stream_id,
            s.client.peer_control_stream_id,
            s.client.peer_qpack_streams.encoder_stream_id,
            s.client.peer_qpack_streams.decoder_stream_id,
        ] {
            if let Some(sid) = stream_id {
                assert_eq!(
                    s.client_send_body(sid, true),
                    Err(Http3Error::FrameUnexpected)
                );

                assert_eq!(
                    s.server_send_body(sid, true),
                    Err(Http3Error::FrameUnexpected)
                );
            }
        }
    }


    #[test]
    fn client_send_priority_update_request() {
        let mut s = Session::new().unwrap();

        let stream_id = 4;

        assert_eq!(
            s.server.take_priority_update(stream_id),
            Err(Http3Error::Done)
        );


        s.client
            .send_priority_update_for_request(
                &mut s.pair.client,
                stream_id,
                &Http3Priority {
                    urgency: 3,
                    incremental: false,
                },
            )
            .unwrap();

        s.move_forward().ok();

        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::PriorityUpdate)));

        let priority_value = s.server.take_priority_update(stream_id).unwrap();
        assert_eq!(
            Http3Priority::try_from(priority_value.as_slice()),
            Ok(Http3Priority {
                urgency: 3,
                incremental: false
            })
        );


        s.client
            .send_priority_update_for_request(
                &mut s.pair.client,
                stream_id,
                &Http3Priority {
                    urgency: 3,
                    incremental: true,
                },
            )
            .unwrap();

        s.move_forward().ok();

        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::PriorityUpdate)));

        let priority_value = s.server.take_priority_update(stream_id).unwrap();
        assert_eq!(
            Http3Priority::try_from(priority_value.as_slice()),
            Ok(Http3Priority {
                urgency: 3,
                incremental: true
            })
        );

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_priority_update_before_request() {
        let mut s = Session::new().unwrap();

        let stream_id = 0;

        s.client
            .send_priority_update_for_request(
                &mut s.pair.client,
                stream_id,
                &Http3Priority {
                    urgency: 3,
                    incremental: false,
                },
            )
            .unwrap();

        s.move_forward().ok();


        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::PriorityUpdate)));

        let priority_value = s.server.take_priority_update(stream_id).unwrap();
        assert_eq!(
            Http3Priority::try_from(priority_value.as_slice()),
            Ok(Http3Priority {
                urgency: 3,
                incremental: false
            })
        );


        let stream = s.server.streams.get(&stream_id).unwrap();
        assert!(!stream.priority_initialized());


        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let stream = s.server.streams.get(&stream_id).unwrap();
        assert!(!stream.priority_initialized());


        let resp_headers = s.send_response(stream_id, false).unwrap();


        let stream = s.server.streams.get(&stream_id).unwrap();
        assert!(stream.priority_initialized());


        let body = s.server_send_body(stream_id, true).unwrap();


        let mut recv_buf = vec![0; body.len()];
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Data)));
        assert_eq!(s.client_recv_body(stream_id, &mut recv_buf), Ok(body.len()));
        assert_eq!(recv_buf, body);
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_multi_priority_update_request() {
        let mut s = Session::new().unwrap();

        let stream_id = 4;


        s.client
            .send_priority_update_for_request(
                &mut s.pair.client,
                stream_id,
                &Http3Priority {
                    urgency: 3,
                    incremental: true,
                },
            )
            .unwrap();

        s.move_forward().ok();


        s.client
            .send_priority_update_for_request(
                &mut s.pair.client,
                stream_id,
                &Http3Priority {
                    urgency: 5,
                    incremental: false,
                },
            )
            .unwrap();

        s.move_forward().ok();

        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::PriorityUpdate)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));

        let priority_value = s.server.take_priority_update(stream_id).unwrap();
        assert_eq!(
            Http3Priority::try_from(priority_value.as_slice()),
            Ok(Http3Priority {
                urgency: 5,
                incremental: false
            })
        );

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }



    #[test]
    fn client_send_priority_update_request_exceed_stream_limits() {
        let mut s = Session::new().unwrap();

        let stream_id = s.pair.server.get_streams().max_streams(true) * 4 + 4;



        assert_eq!(
            s.client.send_priority_update_for_request(
                &mut s.pair.client,
                stream_id,
                &Http3Priority {
                    urgency: 3,
                    incremental: true,
                },
            ),
            Err(Http3Error::IdError)
        );



        let frame = frame::Http3Frame::PriorityUpdateRequest {
            prioritized_element_id: stream_id,
            priority_field_value: b"u=4, i".to_vec(),
        };

        s.client_send_frame(s.client.local_control_stream_id.unwrap(), frame, false)
            .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::IdError));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_priority_update_request_on_closed_stream() {
        let h3_conf = Http3Config::new().unwrap();
        let mut cli_conf = Session::new_test_config(false).unwrap();
        cli_conf.set_ack_eliciting_threshold(1);
        let mut srv_conf = Session::new_test_config(true).unwrap();
        srv_conf.set_ack_eliciting_threshold(1);
        let mut s = Session::new_with_test_config(&mut cli_conf, &mut srv_conf, &h3_conf).unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };


        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));



        assert_eq!(
            s.client.send_priority_update_for_request(
                &mut s.pair.client,
                stream_id,
                &Http3Priority {
                    urgency: 3,
                    incremental: true,
                },
            ),
            Err(Http3Error::FrameUnexpected)
        );

        s.move_forward().ok();


        let frame = frame::Http3Frame::PriorityUpdateRequest {
            prioritized_element_id: stream_id,
            priority_field_value: b"u=4, i".to_vec(),
        };

        s.client_send_frame(s.client.local_control_stream_id.unwrap(), frame, false)
            .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_priority_update_push() {
        let mut s = Session::new().unwrap();

        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::PriorityUpdatePush {
                prioritized_element_id: 5,
                priority_field_value: b"u=4, i".to_vec(),
            },
            false,
        )
        .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_priority_update_request_for_non_request() {
        let mut s = Session::new().unwrap();


        assert_eq!(
            s.client.send_priority_update_for_request(
                &mut s.pair.client,
                1,
                &Http3Priority {
                    urgency: 3,
                    incremental: false,
                },
            ),
            Err(Http3Error::IdError)
        );


        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::PriorityUpdateRequest {
                prioritized_element_id: 1,
                priority_field_value: b"u=4, i".to_vec(),
            },
            false,
        )
        .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::IdError));
    }


    #[test]
    fn client_send_priority_update_request_blocked_by_conn_flow_control() {
        let h3_config = Http3Config::new().unwrap();
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();



        server_config.set_initial_max_data(5 + 8);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();

        assert_eq!(
            s.client.send_priority_update_for_request(
                &mut s.pair.client,
                0,
                &Http3Priority {
                    urgency: 3,
                    incremental: false,
                },
            ),
            Err(Http3Error::StreamBlocked)
        );

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn server_send_priority_update_request() {
        let mut s = Session::new().unwrap();


        assert_eq!(
            s.server.send_priority_update_for_request(
                &mut s.pair.server,
                0,
                &Http3Priority {
                    urgency: 3,
                    incremental: false,
                },
            ),
            Err(Http3Error::FrameUnexpected)
        );


        s.server_send_frame(
            s.server.local_control_stream_id.unwrap(),
            frame::Http3Frame::PriorityUpdateRequest {
                prioritized_element_id: 0,
                priority_field_value: b"u=5, i".to_vec(),
            },
            false,
        )
        .unwrap();

        assert_eq!(s.client_poll(), Err(Http3Error::FrameUnexpected));
    }


    #[test]
    fn server_send_priority_update_push() {
        let mut s = Session::new().unwrap();

        s.server_send_frame(
            s.server.local_control_stream_id.unwrap(),
            frame::Http3Frame::PriorityUpdatePush {
                prioritized_element_id: 5,
                priority_field_value: b"u=4, i".to_vec(),
            },
            false,
        )
        .unwrap();

        assert_eq!(s.client_poll(), Err(Http3Error::FrameUnexpected));
    }

    #[test]
    fn parse_extensible_priority() {
        for (priority, urgency, incremental) in [
            ("", PRIORITY_URGENCY_DEFAULT, PRIORITY_INCREMENTAL_DEFAULT),
            ("i", PRIORITY_URGENCY_DEFAULT, true),
            ("i=?0", PRIORITY_URGENCY_DEFAULT, false),
            ("i=?1", PRIORITY_URGENCY_DEFAULT, true),
            ("u=0", 0, PRIORITY_INCREMENTAL_DEFAULT),
            ("u=0, i", 0, true),
            ("u=0, i=?0", 0, false),
            ("u=0, i=?1", 0, true),
            ("u=3", 3, PRIORITY_INCREMENTAL_DEFAULT),
            ("u=3, i", 3, true),
            ("u=3, i=?0", 3, false),
            ("u=3, i=?1", 3, true),
            ("u=7", 7, PRIORITY_INCREMENTAL_DEFAULT),
            ("u=7, i", 7, true),
            ("u=7, i=?0", 7, false),
            ("u=7, i=?1", 7, true),

            (
                "u=8",
                PRIORITY_URGENCY_UPPER_BOUND,
                PRIORITY_INCREMENTAL_DEFAULT,
            ),
            ("u=8, i", PRIORITY_URGENCY_UPPER_BOUND, true),
            ("u=8, i=?0", PRIORITY_URGENCY_UPPER_BOUND, false),
            ("u=8, i=?1", PRIORITY_URGENCY_UPPER_BOUND, true),
            (
                "u=-1",
                PRIORITY_URGENCY_UPPER_BOUND,
                PRIORITY_INCREMENTAL_DEFAULT,
            ),
            ("u=-1, i", PRIORITY_URGENCY_UPPER_BOUND, true),
            ("u=-1, i=?0", PRIORITY_URGENCY_UPPER_BOUND, false),
            ("u=-1, i=?1", PRIORITY_URGENCY_UPPER_BOUND, true),
            ("u=3, quic", 3, PRIORITY_INCREMENTAL_DEFAULT),
            ("u=3, i, quic", 3, true),
            ("u=3, i=?0, quic", 3, false),
            ("u=3, i=?1, quic", 3, true),
            ("u=5;quic", 5, PRIORITY_INCREMENTAL_DEFAULT),
            ("u=5;quic, i", 5, true),
            ("u=5;quic, i=?0", 5, false),
            ("u=5;quic, i=?1", 5, true),
            ("u=5;quic, i;century", 5, true),
            ("u=5;quic, i=?0;century", 5, false),
            ("u=5;quic, i=?1;century", 5, true),
        ] {
            assert_eq!(
                Http3Priority::try_from(priority.as_ref()).unwrap(),
                Http3Priority {
                    urgency,
                    incremental
                }
            );
        }


        for priority in [
            "0",
            "u=0.2",
            "u=x",
            "u=1,",
            "i=x",
            "i=?x",
            "i=?true",

            "u=(x y), i",

            "u=1, i=(x y)",
        ] {
            assert_eq!(
                Http3Priority::try_from(priority.as_ref()),
                Err(Http3Error::Done)
            );
        }
    }


    #[test]
    fn client_send_goaway_decrease_push_id() {
        let mut s = Session::new().unwrap();





        s.client.send_goaway(&mut s.pair.client, 100).unwrap();
        s.move_forward().ok();
        assert_eq!(s.server_poll(), Ok((0, Http3Event::GoAway)));


        s.client.send_goaway(&mut s.pair.client, 50).unwrap();
        s.move_forward().ok();
        assert_eq!(s.server_poll(), Ok((0, Http3Event::GoAway)));


        s.client.send_goaway(&mut s.pair.client, 25).unwrap();
        s.move_forward().ok();
        assert_eq!(s.server_poll(), Ok((0, Http3Event::GoAway)));


        s.client.send_goaway(&mut s.pair.client, 0).unwrap();
        s.move_forward().ok();
        assert_eq!(s.server_poll(), Ok((0, Http3Event::GoAway)));
    }


    #[test]
    fn server_send_goaway_decrease_stream_id() {
        let mut s = Session::new().unwrap();


        s.server.send_goaway(&mut s.pair.server, 256).unwrap();
        s.move_forward().ok();
        assert_eq!(s.client_poll(), Ok((256, Http3Event::GoAway)));


        s.server.send_goaway(&mut s.pair.server, 128).unwrap();
        s.move_forward().ok();
        assert_eq!(s.client_poll(), Ok((128, Http3Event::GoAway)));


        s.server.send_goaway(&mut s.pair.server, 64).unwrap();
        s.move_forward().ok();
        assert_eq!(s.client_poll(), Ok((64, Http3Event::GoAway)));


        s.server.send_goaway(&mut s.pair.server, 0).unwrap();
        s.move_forward().ok();
        assert_eq!(s.client_poll(), Ok((0, Http3Event::GoAway)));
    }


    #[test]
    fn server_send_goaway_increase_stream_id() {
        let mut s = Session::new().unwrap();


        s.server.send_goaway(&mut s.pair.server, 64).unwrap();
        s.move_forward().ok();
        assert_eq!(s.client_poll(), Ok((64, Http3Event::GoAway)));


        assert_eq!(
            s.server.send_goaway(&mut s.pair.server, 128),
            Err(Http3Error::IdError)
        );


        s.server_send_frame(
            s.server.local_control_stream_id.unwrap(),
            frame::Http3Frame::GoAway { id: 128 },
            false,
        )
        .unwrap();
        assert_eq!(s.client_poll(), Err(Http3Error::IdError));
    }


    #[test]
    fn server_send_goaway_with_invalid_id() {
        let mut s = Session::new().unwrap();


        assert_eq!(
            s.server.send_goaway(&mut s.pair.server, 1),
            Err(Http3Error::IdError)
        );


        s.server_send_frame(
            s.server.local_control_stream_id.unwrap(),
            frame::Http3Frame::GoAway { id: 1 },
            false,
        )
        .unwrap();
        assert_eq!(s.client_poll(), Err(Http3Error::IdError));
    }


    #[test]
    fn server_send_goaway_on_uninitialized_control_stream() {
        let mut s = Session::new().unwrap();

        let h3_config = Http3Config::new().unwrap();
        let mut http3_conn = Http3Connection::new(&h3_config, false).unwrap();

        assert_eq!(
            http3_conn.send_goaway(&mut s.pair.server, 0),
            Err(Http3Error::InternalError)
        );
    }


    #[test]
    fn client_send_request_after_recv_goaway() {
        let mut s = Session::new().unwrap();

        s.server.send_goaway(&mut s.pair.server, 64).unwrap();
        s.move_forward().ok();

        assert_eq!(s.client_poll(), Ok((64, Http3Event::GoAway)));
        assert_eq!(s.send_request(true), Err(Http3Error::IdError));
    }


    #[test]
    fn client_send_massive_requests_exceed_concurrency_limit() {
        let max_bidi_streams = 3;
        let h3_config: Http3Config = Http3Config::new().unwrap();
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();
        server_config.set_initial_max_streams_bidi(max_bidi_streams);

        let mut s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config)
                .unwrap();

        for _ in 0..max_bidi_streams {
            s.send_request(true).unwrap();
        }


        assert_eq!(
            s.send_request(true),
            Err(Http3Error::TransportError(crate::Error::StreamLimitError))
        );
    }


    #[test]
    fn server_create_request_stream() {
        let mut s = Session::new().unwrap();
        assert_eq!(
            s.server.stream_new(&mut s.pair.server),
            Err(Http3Error::TransportError(crate::Error::StreamStateError))
        );
    }


    #[test]
    fn client_send_headers_on_non_request_stream() {
        let mut s = Session::new().unwrap();

        let headers = Session::default_request_headers();
        assert_eq!(
            s.client.send_headers(
                &mut s.pair.client,
                s.client.local_control_stream_id.unwrap(),
                &headers,
                true
            ),
            Err(Http3Error::FrameUnexpected)
        );
    }


    #[test]
    fn server_send_headers_on_non_request_stream() {
        let mut s = Session::new().unwrap();

        let headers = Session::default_request_headers();
        assert_eq!(
            s.server.send_headers(
                &mut s.pair.server,
                s.server.local_control_stream_id.unwrap(),
                &headers,
                true
            ),
            Err(Http3Error::FrameUnexpected)
        );
    }


    #[test]
    fn server_open_control_stream_failed() {
        let h3_config: Http3Config = Http3Config::new().unwrap();
        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();
        server_config.set_initial_max_streams_uni(0);

        assert_eq!(
            Session::new_with_test_config(&mut client_config, &mut server_config, &h3_config).err(),
            Some(Http3Error::TransportError(crate::Error::StreamLimitError))
        );
    }


    #[test]
    fn client_send_max_push_id() {
        let mut s = Session::new().unwrap();

        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::MaxPushId { push_id: 4 },
            false,
        )
        .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
        assert_eq!(s.server.max_push_id, Some(4));

        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::MaxPushId { push_id: 8 },
            false,
        )
        .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::Done));
        assert_eq!(s.server.max_push_id, Some(8));

        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::MaxPushId { push_id: 2 },
            false,
        )
        .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::IdError));
    }


    #[test]
    fn client_send_max_push_id_frame_on_request_stream() {
        let mut s = Session::new().unwrap();

        s.client_send_frame(4, frame::Http3Frame::MaxPushId { push_id: 2 }, false)
            .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::FrameUnexpected));
    }


    #[test]
    fn server_send_max_push_id_frame() {
        let mut s = Session::new().unwrap();

        s.server_send_frame(
            s.server.local_control_stream_id.unwrap(),
            frame::Http3Frame::MaxPushId { push_id: 2 },
            false,
        )
        .unwrap();

        assert_eq!(s.client_poll(), Err(Http3Error::FrameUnexpected));
    }


    #[test]
    fn server_poll_after_connection_error() {
        let mut s = Session::new().unwrap();


        s.client_send_frame(4, frame::Http3Frame::GoAway { id: 2 }, false)
            .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::FrameUnexpected));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let (stream_id, _) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);


        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn server_send_push_promise_on_request_stream() {
        let mut s = Session::new().unwrap();
        let max_push_id = 4;


        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::MaxPushId { push_id: 4 },
            false,
        )
        .unwrap();
        s.client.max_push_id = Some(max_push_id);


        assert_eq!(s.server_poll(), Err(Http3Error::Done));
        assert_eq!(s.server.max_push_id, Some(max_push_id));


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let header_block = s.client.encode_header_fields(&req_headers).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));


        s.server_send_frame(
            stream_id,
            frame::Http3Frame::PushPromise {
                push_id: 1,
                field_section: header_block.into(),
            },
            false,
        )
        .unwrap();


        assert_eq!(s.client_poll(), Err(Http3Error::Done));

        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
    }


    #[test]
    fn server_send_push_promise_before_client_update_max_push_id() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let header_block = s.client.encode_header_fields(&req_headers).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));


        s.server_send_frame(
            stream_id,
            frame::Http3Frame::PushPromise {
                push_id: 0,
                field_section: header_block.into(),
            },
            false,
        )
        .unwrap();

        assert_eq!(s.client_poll(), Err(Http3Error::IdError));
    }


    #[test]
    fn server_send_push_promise_with_a_larger_push_id() {
        let mut s = Session::new().unwrap();
        let max_push_id = 4;


        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::MaxPushId { push_id: 4 },
            false,
        )
        .unwrap();
        s.client.max_push_id = Some(max_push_id);


        assert_eq!(s.server_poll(), Err(Http3Error::Done));
        assert_eq!(s.server.max_push_id, Some(max_push_id));


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let header_block = s.client.encode_header_fields(&req_headers).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));


        s.server_send_frame(
            stream_id,
            frame::Http3Frame::PushPromise {
                push_id: max_push_id + 1,
                field_section: header_block.into(),
            },
            false,
        )
        .unwrap();

        assert_eq!(s.client_poll(), Err(Http3Error::IdError));
    }


    #[test]
    fn server_send_push_promise_frame_on_non_request_stream() {
        let mut s = Session::new().unwrap();

        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let header_block = s.client.encode_header_fields(&req_headers).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));


        s.server_send_frame(
            s.server.local_control_stream_id.unwrap(),
            frame::Http3Frame::PushPromise {
                push_id: 1,
                field_section: header_block.into(),
            },
            false,
        )
        .unwrap();
        assert_eq!(s.client_poll(), Err(Http3Error::FrameUnexpected));

        s.send_response(stream_id, true).unwrap();

        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_push_promise() {
        let mut s = Session::new().unwrap();

        s.client_send_frame(
            4,
            frame::Http3Frame::PushPromise {
                push_id: 1,
                field_section: vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            },
            false,
        )
        .unwrap();

        assert_eq!(s.server_poll(), Err(Http3Error::FrameUnexpected));
    }


    #[test]
    fn client_send_cancel_push_on_control_stream() {
        let mut s = Session::new().unwrap();

        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::CancelPush { push_id: 0 },
            false,
        )
        .unwrap();


        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn server_send_cancel_push_on_control_stream() {
        let mut s = Session::new().unwrap();

        s.server_send_frame(
            s.server.local_control_stream_id.unwrap(),
            frame::Http3Frame::CancelPush { push_id: 0 },
            false,
        )
        .unwrap();

        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_cancel_push_on_request_stream() {
        let mut s = Session::new().unwrap();

        let (stream_id, req_headers) = s.send_request(false).unwrap();

        s.client_send_frame(
            stream_id,
            frame::Http3Frame::CancelPush { push_id: 0 },
            false,
        )
        .unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Err(Http3Error::FrameUnexpected));
    }


    #[test]
    fn server_send_cancel_push_on_request_stream() {
        let mut s = Session::new().unwrap();

        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));

        let resp_headers = s.send_response(stream_id, false).unwrap();

        s.server_send_frame(
            stream_id,
            frame::Http3Frame::CancelPush { push_id: 0 },
            true,
        )
        .unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Err(Http3Error::FrameUnexpected));
    }


    #[test]
    fn server_send_push_stream() {
        let mut s = Session::new().unwrap();
        let max_push_id = 4;


        s.client_send_frame(
            s.client.local_control_stream_id.unwrap(),
            frame::Http3Frame::MaxPushId { push_id: 4 },
            false,
        )
        .unwrap();
        s.client.max_push_id = Some(max_push_id);


        assert_eq!(s.server_poll(), Err(Http3Error::Done));
        assert_eq!(s.server.max_push_id, Some(max_push_id));


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let header_block = s.client.encode_header_fields(&req_headers).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers.clone(),
            fin: true,
        };

        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));


        let push_id = 3;
        s.server_send_frame(
            stream_id,
            frame::Http3Frame::PushPromise {
                push_id,
                field_section: header_block.clone().into(),
            },
            false,
        )
        .unwrap();


        assert_eq!(s.client_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Finished)));


        let push_stream_id = s
            .server
            .open_uni_stream(&mut s.pair.server, stream::HTTP3_PUSH_STREAM_TYPE)
            .unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();


        let len = b.write_varint(push_id).unwrap();
        bytes.truncate(len);
        s.pair
            .server
            .stream_write(push_stream_id, bytes.freeze(), false)
            .unwrap();

        s.server_send_frame(
            push_stream_id,
            frame::Http3Frame::Headers {
                field_section: header_block.clone().into(),
            },
            false,
        )
        .unwrap();
        let payload = vec![0x72, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x80];
        s.server_send_frame(
            push_stream_id,
            frame::Http3Frame::Data {
                data: payload.clone(),
            },
            true,
        )
        .unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        assert_eq!(s.client_poll(), Ok((push_stream_id, headers_event)));
        assert_eq!(s.client_poll(), Ok((push_stream_id, Http3Event::Data)));
        assert_eq!(s.client_poll(), Err(Http3Error::Done));
    }


    #[test]
    fn client_send_push_stream() {
        let mut s = Session::new().unwrap();

        let push_stream_id = s
            .client
            .open_uni_stream(&mut s.pair.client, stream::HTTP3_PUSH_STREAM_TYPE)
            .unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();


        let len = b.write_varint(0).unwrap();
        bytes.truncate(len);
        s.pair
            .client
            .stream_write(push_stream_id, bytes.freeze(), false)
            .unwrap();

        s.move_forward().ok();

        assert_eq!(s.server_poll(), Err(Http3Error::StreamCreationError));
    }


    #[test]
    fn default_settings() {
        let s = Session::new().unwrap();

        let client_settings = s.client.peer_raw_settings().unwrap();
        assert!(client_settings.is_empty());

        let server_settings = s.server.peer_raw_settings().unwrap();
        assert!(server_settings.is_empty());
    }


    #[test]
    fn customized_settings() {
        let max_field_section_size = 65536;
        let qpack_max_table_capacity = 1024;
        let qpack_blocked_streams = 2;

        let mut client_config = Session::new_test_config(false).unwrap();
        let mut server_config = Session::new_test_config(true).unwrap();

        let mut h3_config = Http3Config::new().unwrap();
        h3_config.set_max_field_section_size(max_field_section_size);
        h3_config.set_qpack_max_table_capacity(qpack_max_table_capacity);
        h3_config.set_qpack_blocked_streams(2);

        let s =
            Session::new_with_test_config(&mut client_config, &mut server_config, &mut h3_config)
                .unwrap();

        let client_settings = s.client.peer_raw_settings().unwrap();
        assert_eq!(client_settings.len(), 3);
        assert_eq!(
            s.client.peer_settings.max_field_section_size,
            Some(max_field_section_size)
        );
        assert_eq!(
            s.client.peer_settings.qpack_max_table_capacity,
            Some(qpack_max_table_capacity)
        );
        assert_eq!(
            s.client.peer_settings.qpack_blocked_streams,
            Some(qpack_blocked_streams)
        );
        assert_eq!(s.client.peer_settings.connect_protocol_enabled, None);

        let server_settings = s.server.peer_raw_settings().unwrap();
        assert_eq!(server_settings.len(), 3);
        assert_eq!(
            s.server.peer_settings.max_field_section_size,
            Some(max_field_section_size)
        );
        assert_eq!(
            s.server.peer_settings.qpack_max_table_capacity,
            Some(qpack_max_table_capacity)
        );
        assert_eq!(
            s.server.peer_settings.qpack_blocked_streams,
            Some(qpack_blocked_streams)
        );
        assert_eq!(s.server.peer_settings.connect_protocol_enabled, None);
    }


    #[test]
    fn client_open_multiple_control_streams() {
        let mut s = Session::new().unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();

        let len = b.write_varint(stream::HTTP3_CONTROL_STREAM_TYPE).unwrap();
        bytes.truncate(len);

        s.pair
            .client
            .stream_write(s.client.next_uni_stream_id, bytes.freeze(), false)
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.server_poll(), Err(Http3Error::StreamCreationError));
    }


    #[test]
    fn server_open_multiple_control_streams() {
        let mut s = Session::new().unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();

        let len = b.write_varint(stream::HTTP3_CONTROL_STREAM_TYPE).unwrap();
        bytes.truncate(len);

        s.pair
            .server
            .stream_write(s.server.next_uni_stream_id, bytes.freeze(), false)
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.client_poll(), Err(Http3Error::StreamCreationError));
    }


    #[test]
    fn client_close_control_stream() {
        let mut s = Session::new().unwrap();

        s.pair
            .client
            .stream_write(
                s.client.local_control_stream_id.unwrap(),
                Bytes::new(),
                true,
            )
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.server_poll(), Err(Http3Error::ClosedCriticalStream));
    }


    #[test]
    fn server_close_control_stream() {
        let mut s = Session::new().unwrap();

        s.pair
            .server
            .stream_write(
                s.server.local_control_stream_id.unwrap(),
                Bytes::new(),
                true,
            )
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.client_poll(), Err(Http3Error::ClosedCriticalStream));
    }


    #[test]
    fn client_open_multiple_qpack_encoder_streams() {
        let mut s = Session::new().unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();

        let len = b.write_varint(stream::QPACK_ENCODER_STREAM_TYPE).unwrap();
        bytes.truncate(len);

        s.pair
            .client
            .stream_write(s.client.next_uni_stream_id, bytes.freeze(), false)
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.server_poll(), Err(Http3Error::StreamCreationError));
    }


    #[test]
    fn client_open_multiple_qpack_decoder_streams() {
        let mut s = Session::new().unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();

        let len = b.write_varint(stream::QPACK_DECODER_STREAM_TYPE).unwrap();
        bytes.truncate(len);

        s.pair
            .client
            .stream_write(s.client.next_uni_stream_id, bytes.freeze(), false)
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.server_poll(), Err(Http3Error::StreamCreationError));
    }


    #[test]
    fn server_open_multiple_qpack_encoder_streams() {
        let mut s = Session::new().unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();

        let len = b.write_varint(stream::QPACK_ENCODER_STREAM_TYPE).unwrap();
        bytes.truncate(len);

        s.pair
            .server
            .stream_write(s.server.next_uni_stream_id, bytes.freeze(), false)
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.client_poll(), Err(Http3Error::StreamCreationError));
    }


    #[test]
    fn server_open_multiple_qpack_decoder_streams() {
        let mut s = Session::new().unwrap();

        let mut bytes = BytesMut::zeroed(8);
        let mut b = bytes.as_mut();

        let len = b.write_varint(stream::QPACK_DECODER_STREAM_TYPE).unwrap();
        bytes.truncate(len);

        s.pair
            .server
            .stream_write(s.server.next_uni_stream_id, bytes.freeze(), false)
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.client_poll(), Err(Http3Error::StreamCreationError));
    }


    #[test]
    fn client_close_qpack_encoder_stream() {
        let mut s = Session::new().unwrap();

        s.pair
            .client
            .stream_write(
                s.client.local_qpack_streams.encoder_stream_id.unwrap(),
                Bytes::new(),
                true,
            )
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.server_poll(), Err(Http3Error::ClosedCriticalStream));
    }


    #[test]
    fn client_close_qpack_decoder_stream() {
        let mut s = Session::new().unwrap();

        s.pair
            .client
            .stream_write(
                s.client.local_qpack_streams.decoder_stream_id.unwrap(),
                Bytes::new(),
                true,
            )
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.server_poll(), Err(Http3Error::ClosedCriticalStream));
    }


    #[test]
    fn server_close_qpack_encoder_stream() {
        let mut s = Session::new().unwrap();

        s.pair
            .server
            .stream_write(
                s.server.local_qpack_streams.encoder_stream_id.unwrap(),
                Bytes::new(),
                true,
            )
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.client_poll(), Err(Http3Error::ClosedCriticalStream));
    }


    #[test]
    fn server_close_qpack_decoder_stream() {
        let mut s = Session::new().unwrap();

        s.pair
            .server
            .stream_write(
                s.server.local_qpack_streams.decoder_stream_id.unwrap(),
                Bytes::new(),
                true,
            )
            .unwrap();

        s.move_forward().ok();
        assert_eq!(s.client_poll(), Err(Http3Error::ClosedCriticalStream));
    }


    #[test]
    fn process_streams_without_register_handler() {
        let mut s = Session::new().unwrap();

        assert!(s.client.process_streams(&mut s.pair.client).is_ok());
        assert!(s.server.process_streams(&mut s.pair.server).is_ok());
    }


    #[test]
    fn process_streams_without_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        assert_eq!(stream_id, 0);

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };

        let server_handler = Arc::new(TestHttp3Handler {
            headers: Some(headers_event),
            data: None,
        });
        s.server.set_events_handler(server_handler.clone());


        assert!(s.server.process_streams(&mut s.pair.server).is_ok());
        assert!(s.server.process_streams(&mut s.pair.server).is_ok());


        let resp_headers = s.send_response(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };

        let client_handler = Arc::new(TestHttp3Handler {
            headers: Some(headers_event),
            data: None,
        });
        s.client.set_events_handler(client_handler.clone());


        assert!(s.client.process_streams(&mut s.pair.client).is_ok());
        assert!(s.client.process_streams(&mut s.pair.client).is_ok());
    }


    #[test]
    fn process_streams_with_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();
        assert_eq!(stream_id, 0);
        let req_body = s.client_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };

        let server_handler = Arc::new(TestHttp3Handler {
            headers: Some(headers_event),
            data: Some(req_body),
        });
        s.server.set_events_handler(server_handler.clone());


        assert!(s.server.process_streams(&mut s.pair.server).is_ok());
        assert!(s.server.process_streams(&mut s.pair.server).is_ok());


        let resp_headers = s.send_response(stream_id, false).unwrap();
        let resp_body = s.server_send_body(stream_id, true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: false,
        };

        let client_handler = Arc::new(TestHttp3Handler {
            headers: Some(headers_event),
            data: Some(resp_body),
        });
        s.client.set_events_handler(client_handler.clone());


        assert!(s.client.process_streams(&mut s.pair.client).is_ok());
        assert!(s.client.process_streams(&mut s.pair.client).is_ok());
    }


    #[test]
    fn close_no_exist_stream() {
        let mut s = Session::new().unwrap();

        for stream_id in [0, 4, 8] {
            assert_eq!(s.client.stream_close(&mut s.pair.client, stream_id), Ok(()));
            assert_eq!(s.server.stream_close(&mut s.pair.server, stream_id), Ok(()));
        }
    }


    #[test]
    fn close_non_request_stream() {
        let mut s = Session::new().unwrap();

        for stream_id in [1, 2, 3] {
            assert_eq!(
                s.client.stream_close(&mut s.pair.client, stream_id),
                Err(Http3Error::InternalError)
            );
            assert_eq!(
                s.server.stream_close(&mut s.pair.server, stream_id),
                Err(Http3Error::InternalError)
            );
        }
    }


    #[test]
    fn client_close_request_before_server_consume_any_quic_buffer_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, _req_headers) = s.send_request(false).unwrap();


        assert_eq!(s.client.stream_close(&mut s.pair.client, stream_id), Ok(()));
        s.pair.move_forward().ok();


        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Reset(0))));
        assert!(!s.pair.server.stream_readable(stream_id));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
        assert_eq!(
            s.send_response(stream_id, true),
            Err(Http3Error::TransportError(crate::Error::StreamStateError))
        );


        let (stream_id, req_headers) = s.send_request(true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.client.stream_close(&mut s.pair.client, stream_id), Ok(()));
        s.pair.move_forward().ok();


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
        assert_eq!(
            s.send_response(stream_id, true),
            Err(Http3Error::TransportError(crate::Error::StreamStateError))
        );
    }


    #[test]
    fn server_close_request_before_client_consume_any_quic_buffer_data() {
        let mut s = Session::new().unwrap();


        let (stream_id, req_headers) = s.send_request(false).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: false,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        s.send_response(stream_id, false).unwrap();


        assert_eq!(s.server.stream_close(&mut s.pair.server, stream_id), Ok(()));
        s.pair.move_forward().ok();


        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Reset(0))));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        s.send_response(stream_id, false).unwrap();


        assert_eq!(s.server.stream_close(&mut s.pair.server, stream_id), Ok(()));
        s.pair.move_forward().ok();


        assert_eq!(s.client_poll(), Ok((stream_id, Http3Event::Reset(0))));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let (stream_id, req_headers) = s.send_request(true).unwrap();

        let headers_event = Http3Event::Headers {
            headers: req_headers,
            fin: true,
        };


        assert_eq!(s.server_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Ok((stream_id, Http3Event::Finished)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));


        let resp_headers = s.send_response(stream_id, true).unwrap();
        let headers_event = Http3Event::Headers {
            headers: resp_headers,
            fin: true,
        };


        assert_eq!(s.server.stream_close(&mut s.pair.server, stream_id), Ok(()));
        s.pair.move_forward().ok();


        assert_eq!(s.client_poll(), Ok((stream_id, headers_event)));
        assert_eq!(s.server_poll(), Err(Http3Error::Done));
    }
}

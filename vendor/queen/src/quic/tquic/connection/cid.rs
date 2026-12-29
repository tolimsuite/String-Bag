use std::collections::VecDeque;

use crate::error::Error;
use crate::frame::Frame;
use crate::token::ResetToken;
use crate::ConnectionId;
use crate::Result;

const MAX_CIDS_COUNT: u64 = 16;


#[derive(Default)]
pub struct ConnectionIdItem {

    pub cid: ConnectionId,


    pub seq: u64,


    pub reset_token: Option<u128>,


    pub path_id: Option<usize>,
}


#[derive(Default)]
struct ConnectionIdDeque {

    queue: VecDeque<ConnectionIdItem>,


    capacity: usize,
}

impl ConnectionIdDeque {

    fn new(capacity: usize) -> Self {
        let queue = VecDeque::with_capacity(1);
        Self { queue, capacity }
    }


    fn get(&self, seq: u64) -> Option<&ConnectionIdItem> {
        self.queue.iter().find(|cid| cid.seq == seq)
    }


    fn get_mut(&mut self, seq: u64) -> Option<&mut ConnectionIdItem> {
        self.queue.iter_mut().find(|cid| cid.seq == seq)
    }




    fn insert(&mut self, cid: ConnectionIdItem) -> Result<()> {
        if self.queue.len() == self.capacity {
            return Err(Error::ConnectionIdLimitError);
        }
        self.queue.push_back(cid);
        Ok(())
    }


    fn clear(&mut self) {
        self.queue.clear();
    }


    fn remove(&mut self, seq: u64) -> Result<Option<ConnectionIdItem>> {
        if self.queue.is_empty() {
            return Err(Error::InternalError);
        }
        if self.queue.len() == 1 && self.get(seq).is_some() {
            return Err(Error::InternalError);
        }

        Ok(self
            .queue
            .iter()
            .position(|cid| cid.seq == seq)
            .and_then(|i| self.queue.remove(i)))
    }


    fn remove_lower(&mut self, seq: u64, mut f: impl FnMut(&ConnectionIdItem)) {
        self.queue.retain(|cid| {
            if cid.seq < seq {
                f(cid);
                false
            } else {
                true
            }
        });
    }


    fn enlarge(&mut self, capacity: usize) {
        if capacity > self.capacity {
            self.capacity = capacity;
        }
    }


    fn len(&self) -> usize {
        self.queue.len()
    }


    fn iter(&self) -> impl Iterator<Item = &ConnectionIdItem> {
        self.queue.iter()
    }
}


#[derive(Default)]
pub struct ConnectionIdMgr {

    dcids: ConnectionIdDeque,


    scids: ConnectionIdDeque,



    dcid_limit: usize,


    scid_limit: usize,


    zero_length_scid: bool,


    zero_length_dcid: bool,


    next_scid_seq: u64,


    retire_prior_to: u64,


    scids_to_advertise: VecDeque<u64>,


    largest_peer_retire_prior_to: u64,


    dcids_to_retire: VecDeque<u64>,
}

impl ConnectionIdMgr {
    pub fn new(
        dcid_limit: usize,
        initial_scid: &ConnectionId,
        initial_path_id: usize,
        reset_token: Option<u128>,
    ) -> Self {
        let scid_limit = 2;
        let mut scids = ConnectionIdDeque::new(scid_limit * 2 - 1);
        _ = scids.insert(

            ConnectionIdItem {
                cid: *initial_scid,
                seq: 0,
                reset_token,
                path_id: Some(initial_path_id),
            },
        );

        let dcids = ConnectionIdDeque::new(dcid_limit * 2 - 1);

        ConnectionIdMgr {
            scids,
            dcids,
            dcid_limit,
            scid_limit,
            zero_length_scid: initial_scid.is_empty(),
            next_scid_seq: 1,
            ..Default::default()
        }
    }


    pub fn set_initial_dcid(
        &mut self,
        cid: ConnectionId,
        reset_token: Option<u128>,
        path_id: Option<usize>,
    ) {
        self.zero_length_dcid = cid.is_empty();

        self.dcids.clear();
        let _ = self.dcids.insert(ConnectionIdItem {

            cid,
            seq: 0,
            reset_token,
            path_id,
        });
    }


    pub fn set_scid_limit(&mut self, limit: u64) {
        let limit = std::cmp::min(limit, MAX_CIDS_COUNT) as usize;
        let limit = std::cmp::max(limit, 2);

        self.scid_limit = limit;


        self.scids.enlarge(2 * limit - 1);
    }


    pub fn get_scid(&self, seq: u64) -> Result<&ConnectionIdItem> {
        self.scids.get(seq).ok_or(Error::InternalError)
    }


    pub fn get_dcid(&self, seq: u64) -> Result<&ConnectionIdItem> {
        self.dcids.get(seq).ok_or(Error::InternalError)
    }


    pub fn find_scid(&self, scid: &ConnectionId) -> Option<(u64, Option<usize>)> {
        self.scids.iter().find_map(|c| {
            if c.cid == *scid {
                Some((c.seq, c.path_id))
            } else {
                None
            }
        })
    }


    pub fn mark_scid_used(&mut self, scid_seq: u64, path_id: usize) -> Result<()> {
        let e = self.scids.get_mut(scid_seq).ok_or(Error::InternalError)?;
        e.path_id = Some(path_id);
        Ok(())
    }


    pub fn mark_dcid_used(&mut self, dcid_seq: u64, path_id: usize) -> Result<()> {
        let e = self.dcids.get_mut(dcid_seq).ok_or(Error::InternalError)?;
        e.path_id = Some(path_id);
        Ok(())
    }


    pub fn unused_scids(&self) -> usize {
        self.scids
            .iter()
            .filter(|cid| cid.path_id.is_none())
            .count()
    }


    pub fn unused_dcids(&self) -> usize {
        if self.zero_length_dcid {
            return 0;
        }
        self.dcids.iter().filter(|e| e.path_id.is_none()).count()
    }


    fn lowest_active_scid_seq(&self) -> Result<u64> {
        self.scids
            .iter()
            .filter_map(|cid| {
                if cid.seq >= self.retire_prior_to {
                    Some(cid.seq)
                } else {
                    None
                }
            })
            .min()
            .ok_or(Error::InternalError)
    }


    pub fn lowest_unused_dcid_seq(&self) -> Option<u64> {
        self.dcids
            .iter()
            .filter_map(|cid| {
                if cid.path_id.is_none() {
                    Some(cid.seq)
                } else {
                    None
                }
            })
            .min()
    }


    pub fn add_scid(
        &mut self,
        cid: ConnectionId,
        reset_token: Option<u128>,
        advertise: bool,
        path_id: Option<usize>,
        retire_if_needed: bool,
    ) -> Result<u64> {
        if self.zero_length_scid {
            return Err(Error::InternalError);
        }


        if self.scids.len() >= self.scid_limit {
            if !retire_if_needed {
                return Err(Error::ConnectionIdLimitError);
            }

            self.retire_prior_to = self.lowest_active_scid_seq()? + 1;
        }

        let seq = self.next_scid_seq;
        if seq != 0 && reset_token.is_none() {
            return Err(Error::InternalError);
        }
        self.scids.insert(ConnectionIdItem {
            cid,
            seq,
            reset_token,
            path_id,
        })?;
        self.next_scid_seq += 1;

        self.mark_scid_to_advertise(seq, advertise);
        Ok(seq)
    }




    pub fn add_dcid(
        &mut self,
        cid: ConnectionId,
        seq: u64,
        reset_token: u128,
        retire_prior_to: u64,
    ) -> Result<Vec<(u64, usize)>> {
        if self.zero_length_dcid {
            return Err(Error::ProtocolViolation);
        }

        let mut retired_path_ids = Vec::new();







        if let Some(e) = self.dcids.iter().find(|e| e.cid == cid || e.seq == seq) {
            if e.cid != cid || e.seq != seq || e.reset_token != Some(reset_token) {
                return Err(Error::ProtocolViolation);
            }
            return Ok(retired_path_ids);
        }






        if retire_prior_to > seq {
            return Err(Error::ProtocolViolation);
        }







        if seq < self.largest_peer_retire_prior_to && !self.dcids_to_retire.contains(&seq) {
            self.dcids_to_retire.push_back(seq);
            self.check_dcids_to_retire()?;
            return Ok(retired_path_ids);
        }

        let cid_item = ConnectionIdItem {
            cid,
            seq,
            reset_token: Some(reset_token),
            path_id: None,
        };



        if retire_prior_to > self.largest_peer_retire_prior_to {
            let retired = &mut self.dcids_to_retire;
            self.dcids.remove_lower(retire_prior_to, |cid| {
                retired.push_back(cid.seq);
                if let Some(pid) = cid.path_id {
                    retired_path_ids.push((cid.seq, pid));
                }
            });
            self.largest_peer_retire_prior_to = retire_prior_to;
            self.check_dcids_to_retire()?;
        }






        self.dcids.insert(cid_item)?;

        Ok(retired_path_ids)
    }


    fn check_dcids_to_retire(&self) -> Result<()> {








        if self.dcids_to_retire.len() > self.dcid_limit * 4 {
            return Err(Error::ProtocolViolation);
        }
        Ok(())
    }


    pub fn retire_scid(&mut self, seq: u64, pkt_dcid: &ConnectionId) -> Result<Option<usize>> {



        if seq >= self.next_scid_seq {
            return Err(Error::ProtocolViolation);
        }

        let pid = if let Some(e) = self.scids.remove(seq)? {




            if e.cid == *pkt_dcid {
                return Err(Error::ProtocolViolation);
            }

            self.retire_prior_to = self.lowest_active_scid_seq()?;
            e.path_id
        } else {
            None
        };

        Ok(pid)
    }


    pub fn mark_scid_to_advertise(&mut self, seq: u64, advertise: bool) {
        if advertise {
            self.scids_to_advertise.push_back(seq);
        } else {
            self.scids_to_advertise.retain(|s| *s != seq)
        }
    }



    pub fn mark_dcid_to_retire(&mut self, seq: u64, retire: bool) {
        if retire {
            self.dcids_to_retire.push_back(seq);
        } else {
            self.dcids_to_retire.retain(|s| *s != seq);
        }
    }



    pub fn next_scid_to_advertise(&self) -> Option<u64> {
        self.scids_to_advertise.front().copied()
    }



    pub fn next_dcid_to_retire(&self) -> Option<u64> {
        self.dcids_to_retire.front().copied()
    }


    pub fn create_new_connection_id_frame(&self, seq: u64) -> Result<Frame> {
        let item = self.scids.get(seq).ok_or(Error::InternalError)?;

        let frame = Frame::NewConnectionId {
            seq_num: seq,
            retire_prior_to: self.retire_prior_to,
            conn_id: item.cid,
            reset_token: ResetToken(item.reset_token.ok_or(Error::InternalError)?.to_be_bytes()),
        };
        Ok(frame)
    }


    pub fn need_send_cid_control_frames(&self) -> bool {
        !self.dcids_to_retire.is_empty() || !self.scids_to_advertise.is_empty()
    }


    pub fn zero_length_dcid(&self) -> bool {
        self.zero_length_dcid
    }


    pub fn zero_length_scid(&self) -> bool {
        self.zero_length_scid
    }


    pub fn dcid_iter(&self) -> impl Iterator<Item = &ConnectionIdItem> {
        self.dcids.iter()
    }


    pub fn scid_iter(&self) -> impl Iterator<Item = &ConnectionIdItem> {
        self.scids.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_test_cid_mgr() -> ConnectionIdMgr {
        let scid0 = ConnectionId::random();
        let dcid0 = ConnectionId::random();
        let mut cids = ConnectionIdMgr::new(2, &scid0, 0, None);
        cids.set_scid_limit(2);
        cids.set_initial_dcid(dcid0, None, Some(0));
        cids
    }

    #[test]
    fn cid_queue() -> Result<()> {
        let mut queue = ConnectionIdDeque::new(1);
        assert_eq!(queue.len(), 0);
        assert!(queue.remove(0).is_err());

        assert_eq!(
            queue.insert(ConnectionIdItem {
                cid: ConnectionId::random(),
                seq: 0,
                reset_token: None,
                path_id: None
            }),
            Ok(())
        );
        assert_eq!(
            queue.insert(ConnectionIdItem {
                cid: ConnectionId::random(),
                seq: 1,
                reset_token: None,
                path_id: None
            }),
            Err(Error::ConnectionIdLimitError)
        );
        assert!(queue.remove(0).is_err());

        Ok(())
    }

    #[test]
    fn find_cid() -> Result<()> {
        let scid0 = ConnectionId::random();
        let dcid0 = ConnectionId::random();
        let mut cids = ConnectionIdMgr::new(8, &scid0, 0, None);
        cids.set_scid_limit(8);
        cids.set_initial_dcid(dcid0, None, Some(0));

        assert_eq!(cids.zero_length_scid(), false);
        assert_eq!(cids.zero_length_dcid(), false);
        assert_eq!(cids.get_scid(0)?.cid, scid0);
        assert_eq!(cids.get_dcid(0)?.cid, dcid0);
        assert!(cids.get_scid(1).is_err());
        assert!(cids.get_dcid(1).is_err());

        assert_eq!(cids.find_scid(&scid0), Some((0, Some(0))));
        assert_eq!(cids.find_scid(&dcid0), None);

        Ok(())
    }

    #[test]
    fn add_new_scid() -> Result<()> {
        let mut cids = new_test_cid_mgr();
        assert_eq!(cids.unused_scids(), 0);
        assert_eq!(cids.next_scid_to_advertise(), None);


        let scid1 = ConnectionId::random();
        assert_eq!(
            cids.add_scid(scid1, None, true, None, false),
            Err(Error::InternalError)
        );


        cids.add_scid(scid1, Some(1), true, None, false)?;
        assert_eq!(cids.unused_scids(), 1);
        assert_eq!(cids.next_scid_to_advertise(), Some(1));
        assert_eq!(cids.need_send_cid_control_frames(), true);


        let scid2 = ConnectionId::random();
        assert_eq!(
            cids.add_scid(scid2, Some(2), true, None, false),
            Err(Error::ConnectionIdLimitError)
        );


        let frame = cids.create_new_connection_id_frame(1)?;
        assert_eq!(
            frame,
            Frame::NewConnectionId {
                seq_num: 1,
                retire_prior_to: 0,
                conn_id: scid1,
                reset_token: ResetToken(1_u128.to_be_bytes()),
            }
        );

        cids.mark_scid_to_advertise(1, false);
        assert_eq!(cids.unused_scids(), 1);
        assert_eq!(cids.next_scid_to_advertise(), None);
        assert_eq!(cids.need_send_cid_control_frames(), false);


        cids.mark_scid_used(1, 1)?;
        assert_eq!(cids.unused_scids(), 0);
        assert_eq!(cids.next_scid_to_advertise(), None);

        Ok(())
    }

    #[test]
    fn retire_old_scid() -> Result<()> {
        let mut cids = new_test_cid_mgr();


        let scid1 = ConnectionId::random();
        cids.add_scid(scid1, Some(1), true, None, false)?;
        assert_eq!(cids.unused_scids(), 1);


        cids.mark_scid_to_advertise(1, false);
        assert_eq!(cids.need_send_cid_control_frames(), false);


        let pid = cids.retire_scid(0, &scid1)?;
        assert_eq!(pid, Some(0));
        assert!(cids.get_scid(0).is_err());
        assert_eq!(cids.unused_scids(), 1);
        assert_eq!(cids.next_scid_to_advertise(), None);


        let pid = cids.retire_scid(0, &scid1)?;
        assert_eq!(pid, None);

        Ok(())
    }

    #[test]
    fn add_new_dcid() -> Result<()> {
        let mut cids = new_test_cid_mgr();
        assert_eq!(cids.unused_dcids(), 0);
        assert_eq!(cids.largest_peer_retire_prior_to, 0);


        let dcid1 = ConnectionId::random();
        let affected_paths = cids.add_dcid(dcid1, 2, 2, 2)?;
        assert_eq!(cids.unused_dcids(), 1);
        assert_eq!(cids.largest_peer_retire_prior_to, 2);
        assert_eq!(cids.dcids_to_retire.len(), 1);
        assert_eq!(cids.need_send_cid_control_frames(), true);
        assert_eq!(affected_paths.len(), 1);

        let (dcid_seq, pid) = affected_paths[0];
        assert_eq!(dcid_seq, 0);
        assert_eq!(pid, 0);


        let unused_dcid = cids.lowest_unused_dcid_seq();
        assert_eq!(unused_dcid, Some(2));

        cids.mark_dcid_used(2, 0)?;
        assert_eq!(cids.unused_dcids(), 0);



        let dcid2 = ConnectionId::random();
        let affected_paths = cids.add_dcid(dcid2, 1, 1, 1)?;
        assert_eq!(affected_paths.len(), 0);
        assert_eq!(cids.dcids_to_retire.len(), 2);

        Ok(())
    }

    #[test]
    fn retire_new_dcid() -> Result<()> {
        let mut cids = new_test_cid_mgr();


        let dcid1 = ConnectionId::random();
        cids.add_dcid(dcid1, 1, 1, 1)?;

        assert_eq!(cids.next_dcid_to_retire(), Some(0));
        assert_eq!(cids.need_send_cid_control_frames(), true);


        cids.mark_dcid_to_retire(0, false);
        assert_eq!(cids.next_dcid_to_retire(), None);
        assert_eq!(cids.need_send_cid_control_frames(), false);


        cids.mark_dcid_to_retire(0, true);
        assert_eq!(cids.next_dcid_to_retire(), Some(0));
        assert_eq!(cids.need_send_cid_control_frames(), true);

        Ok(())
    }

    #[test]
    fn zero_length_cid() -> Result<()> {
        let scid0 = ConnectionId {
            len: 0,
            data: [0; 20],
        };
        let dcid0 = ConnectionId {
            len: 0,
            data: [0; 20],
        };
        let mut cids = ConnectionIdMgr::new(2, &scid0, 0, None);
        cids.set_initial_dcid(dcid0, None, Some(0));

        assert!(cids.zero_length_scid());
        assert!(cids.zero_length_dcid());

        assert_eq!(cids.unused_scids(), 0);
        assert_eq!(cids.unused_dcids(), 0);

        assert!(cids
            .add_scid(ConnectionId::random(), None, false, None, false)
            .is_err());
        assert!(cids.add_dcid(ConnectionId::random(), 1, 1, 1).is_err());

        Ok(())
    }

    #[test]
    fn new_scid_exceed_limit() -> Result<()> {
        let mut cids = new_test_cid_mgr();
        cids.add_scid(ConnectionId::random(), Some(1), true, None, false)?;


        let scid2 = ConnectionId::random();
        assert_eq!(
            cids.add_scid(scid2, Some(2), true, None, false),
            Err(Error::ConnectionIdLimitError)
        );


        assert_eq!(cids.add_scid(scid2, Some(2), true, None, true), Ok(2));
        assert_eq!(cids.lowest_active_scid_seq()?, 1);

        Ok(())
    }

    #[test]
    fn invalid_new_connection_id() -> Result<()> {
        let scid0 = ConnectionId::random();
        let dcid0 = ConnectionId::random();
        let mut cids = ConnectionIdMgr::new(2, &scid0, 0, None);
        cids.set_initial_dcid(dcid0, Some(0), Some(0));



        assert_eq!(cids.add_dcid(dcid0, 1, 0, 0), Err(Error::ProtocolViolation));



        assert_eq!(cids.add_dcid(dcid0, 0, 1, 0), Err(Error::ProtocolViolation));



        assert_eq!(
            cids.add_dcid(ConnectionId::random(), 0, 1, 0),
            Err(Error::ProtocolViolation)
        );



        assert_eq!(
            cids.add_dcid(ConnectionId::random(), 1, 1, 2),
            Err(Error::ProtocolViolation)
        );


        assert!(cids.add_dcid(dcid0, 0, 0, 0).is_ok());

        Ok(())
    }

    #[test]
    fn invalid_retire_connection_id() -> Result<()> {
        let scid0 = ConnectionId::random();
        let dcid0 = ConnectionId::random();
        let mut cids = ConnectionIdMgr::new(2, &scid0, 0, None);
        cids.set_initial_dcid(dcid0, Some(0), Some(0));
        let scid1 = ConnectionId::random();
        cids.add_scid(scid1, Some(1), true, None, false)?;


        cids.mark_scid_to_advertise(1, false);


        assert_eq!(cids.retire_scid(2, &scid1), Err(Error::ProtocolViolation));


        assert_eq!(cids.retire_scid(0, &scid0), Err(Error::ProtocolViolation));

        Ok(())
    }

    #[test]
    fn new_connection_id_flood() -> Result<()> {
        let dcid_limit = 8;
        let scid0 = ConnectionId::random();
        let dcid0 = ConnectionId::random();
        let mut cids = ConnectionIdMgr::new(dcid_limit, &scid0, 0, None);
        cids.set_initial_dcid(dcid0, Some(0), Some(0));

        let max_dcids_to_retire = dcid_limit * 4;
        for i in 1..50 {

            let dcid = ConnectionId::random();
            let ret = cids.add_dcid(dcid, i, i as u128, i);
            if cids.dcids_to_retire.len() > max_dcids_to_retire {
                assert_eq!(ret, Err(Error::ProtocolViolation));
            }
        }
        assert!(cids.dcids_to_retire.len() <= max_dcids_to_retire + 1);

        Ok(())
    }
}

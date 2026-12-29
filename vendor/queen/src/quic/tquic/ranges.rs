use std::ops::Range;

use std::collections::BTreeMap;
use std::collections::Bound::Excluded;
use std::collections::Bound::Included;
use std::collections::Bound::Unbounded;
use std::collections::btree_map;

#[derive(Clone, PartialEq, Eq, PartialOrd)]
pub struct RangeSet {
    set: BTreeMap<u64, u64>,

    capacity: usize,
}

impl RangeSet {
    pub fn new(capacity: usize) -> Self {
        RangeSet {
            set: BTreeMap::default(),
            capacity,
        }
    }

    pub fn insert(&mut self, mut range: Range<u64>) {
        if range.is_empty() {
            return;
        }

        if let Some(r) = self.prev_to(range.start) {
            if r.end >= range.end {
                return;
            } else if r.end >= range.start {
                self.set.remove(&r.start);
                range.start = r.start;
            }
        }

        while let Some(r) = self.next_to(range.start) {
            if r.start > range.end {
                break;
            }

            self.set.remove(&r.start);
            range.end = std::cmp::max(r.end, range.end);
        }

        if self.len() >= self.capacity {
            self.set.pop_first();
        }

        self.set.insert(range.start, range.end);
    }

    pub fn add_elem(&mut self, elem: u64) {
        self.insert(elem..elem + 1);
    }

    pub fn remove(&mut self, range: Range<u64>) {
        if self.is_empty() || range.is_empty() {
            return;
        }

        if let Some(r) = self.prev_to(range.start)
            && r.end > range.start
        {
            self.set.remove(&r.start);

            if r.start < range.start {
                self.set.insert(r.start, range.start);
            }

            if r.end > range.end {
                self.set.insert(range.end, r.end);
            }

            if r.end >= range.end {
                return;
            }
        }

        while let Some(r) = self.next_to(range.start) {
            if r.start > range.end {
                break;
            }

            self.set.remove(&r.start);
            if r.end > range.end {
                self.set.insert(range.end, r.end);
                break;
            }
        }
    }

    pub fn remove_elem(&mut self, elem: u64) {
        self.remove(elem..elem + 1);
    }

    pub fn remove_until(&mut self, elem: u64) {
        let ranges: Vec<Range<u64>> = self
            .set
            .range((Unbounded, Included(&elem)))
            .map(|(&s, &e)| s..e)
            .collect();

        for r in ranges {
            self.set.remove(&r.start);

            if r.end > elem + 1 {
                let start = elem + 1;
                self.insert(start..r.end);
            }
        }
    }

    pub fn clear(&mut self) {
        self.set.clear();
    }

    pub fn filter(&self, range: Range<u64>) -> Option<Range<u64>> {
        if self.is_empty() {
            return Some(range);
        }

        let mut new_start = range.start;
        let mut new_end = range.end;

        if let Some(r) = self.prev_to(range.start) {
            if r.end >= range.end {
                return None;
            } else if r.end > range.start {
                new_start = r.end;
            }
        }

        if let Some(r) = self.next_after(range.start)
            && r.start < range.end
        {
            new_end = r.start;
        }

        Some(new_start..new_end)
    }

    pub fn is_empty(&self) -> bool {
        self.set.is_empty()
    }

    pub fn min(&self) -> Option<u64> {
        self.iter().next().map(|x| x.start)
    }

    #[allow(clippy::manual_next_back)]
    pub fn max(&self) -> Option<u64> {
        self.iter().rev().next().map(|x| x.end - 1)
    }

    pub fn len(&self) -> usize {
        self.set.len()
    }

    pub fn iter(&self) -> Iter<'_> {
        Iter {
            set: self.set.iter(),
        }
    }

    pub fn flatten(&self) -> Flatten<'_> {
        Flatten {
            set: self.set.iter(),
            next: 0,
            end: 0,
        }
    }

    fn prev_to(&self, elem: u64) -> Option<Range<u64>> {
        self.set
            .range((Unbounded, Included(elem)))
            .map(|(&s, &e)| s..e)
            .next_back()
    }

    fn next_to(&self, elem: u64) -> Option<Range<u64>> {
        self.set
            .range((Included(elem), Unbounded))
            .map(|(&s, &e)| s..e)
            .next()
    }

    fn next_after(&self, elem: u64) -> Option<Range<u64>> {
        self.set
            .range((Excluded(elem), Unbounded))
            .map(|(&s, &e)| s..e)
            .next()
    }

    pub fn contains(&self, elem: u64) -> bool {
        if let Some(prev) = self.prev_to(elem)
            && prev.contains(&elem)
        {
            return true;
        }
        if let Some(next) = self.next_to(elem)
            && next.contains(&elem)
        {
            return true;
        }
        false
    }

    pub fn peek_min(&self) -> Option<Range<u64>> {
        let (&start, &end) = self.set.iter().next()?;
        Some(start..end)
    }

    pub fn pop_min(&mut self) -> Option<Range<u64>> {
        let result = self.peek_min()?;
        self.set.remove(&result.start);
        Some(result)
    }
}

impl Default for RangeSet {
    fn default() -> Self {
        Self::new(usize::MAX)
    }
}

impl PartialEq<Range<u64>> for RangeSet {
    fn eq(&self, other: &Range<u64>) -> bool {
        self.len() == 1 && self.peek_min().unwrap() == *other
    }
}

impl std::fmt::Debug for RangeSet {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let ranges: Vec<Range<u64>> = self
            .iter()
            .map(|mut r| {
                r.end -= 1;
                r
            })
            .collect();

        write!(f, "{ranges:?}")
    }
}

pub struct Iter<'a> {
    set: btree_map::Iter<'a, u64, u64>,
}

impl Iterator for Iter<'_> {
    type Item = Range<u64>;

    fn next(&mut self) -> Option<Range<u64>> {
        let (&start, &end) = self.set.next()?;
        Some(start..end)
    }
}

impl DoubleEndedIterator for Iter<'_> {
    fn next_back(&mut self) -> Option<Range<u64>> {
        let (&start, &end) = self.set.next_back()?;
        Some(start..end)
    }
}

impl ExactSizeIterator for Iter<'_> {
    fn len(&self) -> usize {
        self.set.len()
    }
}

pub struct Flatten<'a> {
    set: btree_map::Iter<'a, u64, u64>,
    next: u64,
    end: u64,
}

impl Iterator for Flatten<'_> {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        if self.next == self.end {
            let (&start, &end) = self.set.next()?;

            self.next = start;
            self.end = end;
        }

        let next = self.next;
        self.next += 1;

        Some(next)
    }
}

impl DoubleEndedIterator for Flatten<'_> {
    fn next_back(&mut self) -> Option<u64> {
        if self.next == self.end {
            let (&start, &end) = self.set.next_back()?;

            self.next = start;
            self.end = end;
        }

        self.end -= 1;

        Some(self.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capacity() {
        let mut r = RangeSet::new(5);
        assert_eq!(r.len(), 0);
        assert_eq!(r.min(), None);
        assert_eq!(r.max(), None);

        r.insert(200..300);
        assert_eq!(r.len(), 1);
        assert_eq!(r.min(), Some(200));
        assert_eq!(r.max(), Some(299));

        r.insert(400..500);
        assert_eq!(r.len(), 2);
        assert_eq!(r.min(), Some(200));
        assert_eq!(r.max(), Some(499));

        r.insert(20..30);
        assert_eq!(r.len(), 3);
        assert_eq!(r.min(), Some(20));
        assert_eq!(r.max(), Some(499));

        r.insert(40..50);
        assert_eq!(r.len(), 4);
        assert_eq!(r.min(), Some(20));
        assert_eq!(r.max(), Some(499));

        r.insert(60..70);
        assert_eq!(r.len(), 5);
        assert_eq!(r.min(), Some(20));
        assert_eq!(r.max(), Some(499));

        r.insert(90..100);
        assert_eq!(r.len(), 5);
        assert_eq!(r.min(), Some(40));
        assert_eq!(r.max(), Some(499));

        r.insert(110..120);
        assert_eq!(r.len(), 5);
        assert_eq!(r.min(), Some(60));
        assert_eq!(r.max(), Some(499));
    }

    #[test]
    fn insert_empty_range() {
        let mut r = RangeSet::default();
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        r.insert(0..0);
        assert_eq!(r.len(), 0);
        assert_eq!(r.iter().next(), None);
        assert_eq!(r.iter().next_back(), None);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        r.insert(7..11);
        assert_eq!(r.len(), 1);
        assert_eq!(r.iter().next(), Some(7..11));
        assert_eq!(r.iter().next_back(), Some(7..11));
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[7, 8, 9, 10]);

        r.insert(std::ops::Range { start: 13, end: 10 });
        assert_eq!(r.len(), 1);
        assert_eq!(r.iter().next(), Some(7..11));
        assert_eq!(r.iter().next_back(), Some(7..11));
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[7, 8, 9, 10]);
    }

    #[test]
    fn insert_without_overlap() {
        let mut r = RangeSet::default();
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        r.insert(7..11);
        assert_eq!(r.len(), 1);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[7, 8, 9, 10]);

        r.insert(13..16);
        assert_eq!(r.len(), 2);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[7, 8, 9, 10, 13, 14, 15]
        );

        r.insert(3..5);
        assert_eq!(r.len(), 3);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[3, 4, 7, 8, 9, 10, 13, 14, 15]
        );
    }

    #[test]
    fn insert_overlap() {
        let mut r = RangeSet::default();
        assert_eq!(r.len(), 0);
        assert_eq!(r.min(), None);
        assert_eq!(r.max(), None);

        r.insert(10..20);
        assert_eq!(r.len(), 1);
        assert_eq!(r.min(), Some(10));
        assert_eq!(r.max(), Some(19));

        r.insert(15..25);
        assert_eq!(r.len(), 1);
        assert_eq!(r.min(), Some(10));
        assert_eq!(r.max(), Some(24));

        r.insert(25..30);
        assert_eq!(r.len(), 1);
        assert_eq!(r.min(), Some(10));
        assert_eq!(r.max(), Some(29));

        r.insert(5..10);
        assert_eq!(r.len(), 1);
        assert_eq!(r.min(), Some(5));
        assert_eq!(r.max(), Some(29));

        r.insert(1..8);
        assert_eq!(r.len(), 1);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(29));

        r.insert(40..60);
        assert_eq!(r.len(), 2);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(59));

        r.insert(70..80);
        assert_eq!(r.len(), 3);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(79));

        r.insert(5..25);
        assert_eq!(r.len(), 3);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(79));

        r.insert(40..60);
        assert_eq!(r.len(), 3);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(79));

        r.insert(25..30);
        assert_eq!(r.len(), 3);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(79));

        r.insert(70..75);
        assert_eq!(r.len(), 3);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(79));

        r.insert(25..75);
        assert_eq!(r.len(), 1);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(79));
    }

    #[test]
    fn remove() {
        let mut r = RangeSet::default();
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        r.remove(1..5);
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        for i in [1, 8, 15, 22] {
            r.insert(i..i + 5);
        }
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[
                1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26
            ]
        );

        r.remove(1..1);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[
                1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26
            ]
        );

        r.remove(1..2);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[
                2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26
            ]
        );

        r.remove(3..6);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[2, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26]
        );

        r.remove(8..10);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[2, 10, 11, 12, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26]
        );

        r.remove(12..13);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[2, 10, 11, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26]
        );

        r.remove(22..24);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[2, 10, 11, 15, 16, 17, 18, 19, 24, 25, 26]
        );

        r.remove(26..27);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[2, 10, 11, 15, 16, 17, 18, 19, 24, 25]
        );

        r.remove(10..12);
        assert_eq!(r.len(), 3);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[2, 15, 16, 17, 18, 19, 24, 25]
        );

        r.remove(2..20);
        assert_eq!(r.len(), 1);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[24, 25]);

        r.remove(24..26);
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());
    }

    #[test]
    fn remove_cross_multi_ranges() {
        let mut r = RangeSet::default();

        for i in [1, 4, 7, 10, 13] {
            r.insert(i..i + 2);
        }
        assert_eq!(r.len(), 5);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[1, 2, 4, 5, 7, 8, 10, 11, 13, 14]
        );

        r.remove(2..8);
        assert_eq!(r.len(), 4);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[1, 8, 10, 11, 13, 14]);

        r.remove(8..14);
        assert_eq!(r.len(), 2);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[1, 14]);

        r.remove(1..15);
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());
    }

    #[test]
    fn remove_until() {
        let mut r = RangeSet::default();

        for i in [1, 6, 11, 16, 21] {
            r.insert(i..i + 3);
        }
        assert_eq!(r.len(), 5);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[1, 2, 3, 6, 7, 8, 11, 12, 13, 16, 17, 18, 21, 22, 23]
        );

        r.remove_until(0);
        assert_eq!(r.len(), 5);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[1, 2, 3, 6, 7, 8, 11, 12, 13, 16, 17, 18, 21, 22, 23]
        );

        r.remove_until(1);
        assert_eq!(r.len(), 5);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[2, 3, 6, 7, 8, 11, 12, 13, 16, 17, 18, 21, 22, 23]
        );

        r.remove_until(2);
        assert_eq!(r.len(), 5);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[3, 6, 7, 8, 11, 12, 13, 16, 17, 18, 21, 22, 23]
        );

        r.remove_until(7);
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[8, 11, 12, 13, 16, 17, 18, 21, 22, 23]
        );

        r.remove_until(14);
        assert_eq!(r.len(), 2);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[16, 17, 18, 21, 22, 23]
        );

        r.remove_until(20);
        assert_eq!(r.len(), 1);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[21, 22, 23]);

        r.remove_until(24);
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        for i in [1, 6, 11, 16, 21] {
            r.insert(i..i + 3);
        }
        assert_eq!(r.len(), 5);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[1, 2, 3, 6, 7, 8, 11, 12, 13, 16, 17, 18, 21, 22, 23]
        );

        r.remove_until(25);
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        r.remove_until(30);
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());
    }

    #[test]
    fn clear() {
        let mut r = RangeSet::default();
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        r.clear();
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        for i in [1, 8, 15, 22] {
            r.insert(i..i + 5);
        }
        assert_eq!(r.len(), 4);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[
                1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 22, 23, 24, 25, 26
            ]
        );

        r.clear();
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());
    }

    #[test]
    fn filter() {
        let cases = [
            (vec![2..4, 6..8], 0..2, Some(0..2)),
            (vec![2..4, 6..8], 4..6, Some(4..6)),
            (vec![2..4, 6..8], 8..9, Some(8..9)),
            (vec![], 8..9, Some(8..9)),
            (vec![2..4, 6..8], 2..4, None),
            (vec![2..4, 6..8], 6..8, None),
            (vec![2..4, 6..8], 2..3, None),
            (vec![2..4, 6..8], 3..4, None),
            (vec![2..4, 6..8], 6..7, None),
            (vec![2..4, 6..8], 7..8, None),
            (vec![2..4, 6..8], 0..4, Some(0..2)),
            (vec![2..4, 6..8], 2..5, Some(4..5)),
            (vec![2..4, 6..8], 5..8, Some(5..6)),
            (vec![2..4, 6..8], 6..9, Some(8..9)),
            (vec![2..4, 6..8], 3..5, Some(4..5)),
            (vec![2..4, 6..8], 7..9, Some(8..9)),
            (vec![2..4, 6..8], 0..3, Some(0..2)),
            (vec![2..4, 6..8], 5..7, Some(5..6)),
            (vec![2..4, 6..8], 0..5, Some(0..2)),
            (vec![2..4, 6..8], 5..9, Some(5..6)),
            (vec![2..4, 6..8], 3..7, Some(4..6)),
            (vec![2..4, 6..8], 3..9, Some(4..6)),
            (vec![2..4, 6..8], 0..7, Some(0..2)),
            (vec![2..4, 6..8], 0..9, Some(0..2)),
        ];
        for case in cases {
            let mut rs = RangeSet::default();
            for r in case.0 {
                rs.insert(r);
            }
            assert_eq!(rs.filter(case.1), case.2);
        }

        let mut rs = RangeSet::default();
        for r in [2..4, 6..8] {
            rs.insert(r);
        }
        for i in 0..10 {
            for j in i + 1..11 {
                let res = rs.filter(i..j);
                if (i < 2 && j <= 2) || (i >= 4 && j <= 6) || i >= 8 {
                    assert_eq!(res, Some(i..j), "{:?} want {:?}, got {:?}", i..j, i..j, res)
                } else if i < 2 && j > 2 {
                    assert_eq!(res, Some(i..2), "{:?} want {:?}, got {:?}", i..j, i..2, res)
                } else if (2..=4).contains(&i) && j > 4 && j <= 6 {
                    assert_eq!(res, Some(4..j), "{:?} want {:?}, got {:?}", i..j, 4..j, res)
                } else if (2..=4).contains(&i) && j > 6 {
                    assert_eq!(res, Some(4..6), "{:?} want {:?}, got {:?}", i..j, 4..6, res)
                } else if (4..6).contains(&i) && j >= 6 {
                    assert_eq!(res, Some(i..6), "{:?} want {:?}, got {:?}", i..j, i..6, res)
                } else if (6..8).contains(&i) && j > 8 {
                    assert_eq!(res, Some(8..j), "{:?} want {:?}, got {:?}", i..j, 8..j, res)
                } else {
                    assert_eq!(res, None, "{:?} want None, got {:?}", i..j, res)
                }
            }
        }
    }

    #[test]
    fn add_elem() {
        let mut r = RangeSet::default();
        assert_eq!(r.len(), 0);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &Vec::<u64>::new());

        for i in [1, 8, 15] {
            r.insert(i..i + 5);
        }
        assert_eq!(r.len(), 3);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19]
        );

        r.add_elem(0);
        r.add_elem(20);
        assert_eq!(r.len(), 3);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 20]
        );

        for i in [0, 1, 5, 8, 12, 15, 20] {
            r.add_elem(i);
        }
        assert_eq!(r.len(), 3);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 20]
        );

        for i in [2, 3, 4, 9, 10, 11, 16, 17, 18] {
            r.add_elem(i);
        }
        assert_eq!(r.len(), 3);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[0, 1, 2, 3, 4, 5, 8, 9, 10, 11, 12, 15, 16, 17, 18, 19, 20]
        );

        for i in [6, 7, 13, 14] {
            r.add_elem(i);
        }
        assert_eq!(r.len(), 1);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20
            ]
        );

        for i in [40, 36, 35, 30, 25] {
            r.add_elem(i);
        }
        assert_eq!(r.len(), 5);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 25, 30,
                35, 36, 40
            ]
        );
    }

    #[test]
    fn prev_to() {
        let mut r = RangeSet::default();

        for i in [1, 8, 15, 22] {
            r.insert(i..i + 5);
        }

        assert_eq!(r.prev_to(0), None);

        for i in [1, 2, 5, 6, 7] {
            assert_eq!(r.prev_to(i), Some(1..6));
        }

        for i in [8, 9, 12, 13, 14] {
            assert_eq!(r.prev_to(i), Some(8..13));
        }

        for i in [22, 23, 26, 27, 28] {
            assert_eq!(r.prev_to(i), Some(22..27));
        }
    }

    #[test]
    fn next_to() {
        let mut r = RangeSet::default();

        for i in [1, 8, 15, 22] {
            r.insert(i..i + 5);
        }

        for i in [0, 1] {
            assert_eq!(r.next_to(i), Some(1..6));
        }

        for i in [6, 7, 8] {
            assert_eq!(r.next_to(i), Some(8..13));
        }

        for i in [13, 14, 15] {
            assert_eq!(r.next_to(i), Some(15..20));
        }

        for i in [20, 21, 22] {
            assert_eq!(r.next_to(i), Some(22..27));
        }

        for i in [23, 27, 28] {
            assert_eq!(r.next_to(i), None);
        }
    }

    #[test]
    fn contains() {
        let mut r = RangeSet::default();

        r.insert(2..6);
        r.insert(8..13);

        for i in [0, 1] {
            assert!(!r.contains(i));
        }
        for i in 2..6 {
            assert!(r.contains(i));
        }
        for i in [6, 7] {
            assert!(!r.contains(i));
        }
        for i in 8..13 {
            assert!(r.contains(i));
        }
        for i in 13..20 {
            assert!(!r.contains(i));
        }
    }

    #[test]
    fn flatten() {
        let mut r = RangeSet::default();
        assert_eq!(r.len(), 0);

        let empty: &[u64] = &[];
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &empty);

        r.insert(0..1);
        assert_eq!(r.len(), 1);

        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[0]);
        assert_eq!(&r.flatten().rev().collect::<Vec<u64>>(), &[0]);

        r.insert(10..13);
        assert_eq!(r.len(), 2);
        assert_eq!(&r.flatten().collect::<Vec<u64>>(), &[0, 10, 11, 12]);
        assert_eq!(&r.flatten().rev().collect::<Vec<u64>>(), &[12, 11, 10, 0]);

        r.insert(5..8);
        assert_eq!(r.len(), 3);
        assert_eq!(
            &r.flatten().collect::<Vec<u64>>(),
            &[0, 5, 6, 7, 10, 11, 12]
        );
        assert_eq!(
            &r.flatten().rev().collect::<Vec<u64>>(),
            &[12, 11, 10, 7, 6, 5, 0]
        );
    }

    #[test]
    fn partial_eq() {
        let mut r = RangeSet::default();
        assert_ne!(r, 0..0);

        let final_range = Range { start: 1, end: 100 };

        r.insert(1..10);
        assert_ne!(r, final_range);

        r.insert(30..40);
        assert_ne!(r, final_range);

        r.insert(20..30);
        assert_ne!(r, final_range);

        r.insert(25..100);
        assert_ne!(r, final_range);

        r.insert(5..20);
        assert_eq!(r, final_range);
    }

    #[test]
    fn smallest_largest() {
        let mut r = RangeSet::default();
        assert_eq!(r.min(), None);
        assert_eq!(r.max(), None);

        r.insert(200..300);
        assert_eq!(r.min(), Some(200));
        assert_eq!(r.max(), Some(299));

        r.insert(400..500);
        assert_eq!(r.min(), Some(200));
        assert_eq!(r.max(), Some(499));

        r.insert(10..20);
        assert_eq!(r.min(), Some(10));
        assert_eq!(r.max(), Some(499));

        r.insert(600..700);
        assert_eq!(r.min(), Some(10));
        assert_eq!(r.max(), Some(699));

        r.insert(1..600);
        assert_eq!(r.min(), Some(1));
        assert_eq!(r.max(), Some(699));
    }

    #[test]
    fn peek_min() {
        let mut r = RangeSet::default();
        assert_eq!(r.peek_min(), None);

        for range in [(50..60), (30..40), (10..20)].iter() {
            r.insert(range.clone());
            assert_eq!(r.peek_min(), Some(range.clone()));
        }
    }

    #[test]
    fn pop_min() {
        let mut r = RangeSet::default();
        assert_eq!(r.pop_min(), None);

        for range in [(50..60), (30..40), (10..20)].iter() {
            r.insert(range.clone());
        }

        for range in [(10..20), (30..40), (50..60)].iter() {
            assert_eq!(r.pop_min(), Some(range.clone()));
        }

        assert_eq!(r.pop_min(), None);
    }
}

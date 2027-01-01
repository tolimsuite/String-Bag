use smooth_core::calendars::{vietnamese, Day};
use smooth_core::config::Calendar;
use smooth_core::date::Date;
use std::cell::RefCell;
use std::rc::Rc;

const PERSIAN_MONTHS: [&str; 12] = ["Farvardin", "Ordibehesht", "Khordad", "Tir", "Mordad", "Shahrivar", "Mehr", "Aban", "Azar", "Dey", "Bahman", "Esfand"];
const ISLAMIC_MONTHS: [&str; 12] =
    ["Muharram", "Safar", "Rabi' al-awwal", "Rabi' al-thani", "Jumada al-awwal", "Jumada al-thani", "Rajab", "Sha'ban", "Ramadan", "Shawwal", "Dhu al-Qi'dah", "Dhu al-Hijjah"];

fn persian(day: Date) -> Option<(i32, u8, u8)> {
    let gy = day.y - 1600;
    let gm = day.m as i32 - 1;
    let gd = day.d as i32 - 1;
    let leap = |y: i32| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let month_days = [31, 28 + i32::from(leap(day.y)), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(0..12).contains(&gm) || gd < 0 || gd >= month_days[gm as usize] {
        return None;
    }
    let mut g_day_no = 365 * gy + (gy + 3).div_euclid(4) - (gy + 99).div_euclid(100) + (gy + 399).div_euclid(400);
    g_day_no += month_days.iter().take(gm as usize).sum::<i32>() + gd;
    let mut j_day_no = g_day_no - 79;
    let j_np = j_day_no.div_euclid(12053);
    j_day_no = j_day_no.rem_euclid(12053);
    let mut jy = 979 + 33 * j_np + 4 * j_day_no.div_euclid(1461);
    j_day_no = j_day_no.rem_euclid(1461);
    if j_day_no >= 366 {
        jy += (j_day_no - 1).div_euclid(365);
        j_day_no = (j_day_no - 1).rem_euclid(365);
    }
    let (jm, jd) = if j_day_no < 186 {
        (j_day_no / 31 + 1, j_day_no % 31 + 1)
    } else {
        let rest = j_day_no - 186;
        if rest < 150 {
            (rest / 30 + 7, rest % 30 + 1)
        } else {
            (12, rest - 150 + 1)
        }
    };
    Some((jy, jm as u8, jd as u8))
}

fn gregorian_to_jd(day: Date) -> i64 {
    let a = (14 - day.m as i64) / 12;
    let y = day.y as i64 + 4800 - a;
    let m = day.m as i64 + 12 * a - 3;
    day.d as i64 + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
}

fn islamic(day: Date) -> Option<(i32, u8, u8)> {
    let jd = gregorian_to_jd(day);
    let l = jd - 1948440 + 10632;
    let n = (l - 1).div_euclid(10631);
    let l = l - 10631 * n + 354;
    let j = (10985 - l).div_euclid(5316) * (50 * l).div_euclid(17719) + l.div_euclid(5670) * (43 * l).div_euclid(15238);
    let l = l - (30 - j).div_euclid(15) * (17719 * j).div_euclid(50) - j.div_euclid(16) * (15238 * j).div_euclid(43) + 29;
    let month = (24 * l).div_euclid(709);
    let d = l - (709 * month).div_euclid(24);
    let year = 30 * n + j - 30;
    if !(1..=12).contains(&month) || !(1..=30).contains(&d) {
        return None;
    }
    Some((year as i32, month as u8, d as u8))
}

fn day_from_parts(number: u8, month_index: u8, year: i32, months: &[&str; 12], digits: String) -> Day {
    let month = months[(month_index.max(1) as usize - 1) % 12].to_string();
    let number = number.to_string();
    let full = format!("{number} {month}");
    Day { number, month: month.clone(), title: month, year: year.to_string(), full, digits }
}

fn gregorian(day: Date) -> Day {
    let month = smooth_core::i18n::month(day.m).to_string();
    let number = day.d.to_string();
    let language = smooth_core::i18n::language_code();
    let full = if language == "en" { format!("{month} {number}") } else { format!("{number} {month}") };
    let digits = if language == "en" { format!("{}/{}/{}", day.m, day.d, day.y) } else { format!("{}/{}/{}", day.d, day.m, day.y) };
    Day { number, month: month.clone(), title: month, year: day.y.to_string(), full, digits }
}

fn compute(of: Calendar, day: Date) -> Option<Day> {
    match of {
        Calendar::Off => None,
        Calendar::Gregorian => Some(gregorian(day)),
        Calendar::Persian => {
            let (y, m, d) = persian(day)?;
            let digits = format!("{}/{}/{}", m, d, y);
            Some(day_from_parts(d, m, y, &PERSIAN_MONTHS, digits))
        }
        Calendar::Islamic => {
            let (y, m, d) = islamic(day)?;
            let digits = format!("{}/{}/{}", m, d, y);
            Some(day_from_parts(d, m, y, &ISLAMIC_MONTHS, digits))
        }
        Calendar::Vietnamese => Some(vietnamese(day)),
        Calendar::Hebrew | Calendar::Chinese | Calendar::Korean => None,
    }
}

type CacheEntry = (Calendar, &'static str, Date, Option<Rc<Day>>);

pub fn day(of: Calendar, day: Date) -> Option<Rc<Day>> {
    thread_local!(static CACHE: RefCell<Vec<CacheEntry>> = const { RefCell::new(Vec::new()) });
    let tag = smooth_core::i18n::tag();
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, _, _, value)) = cache.iter().find(|(c, t, d, _)| *c == of && *t == tag && *d == day) {
            return value.clone();
        }
        if cache.len() > 512 {
            cache.clear();
        }
        let value = compute(of, day).map(Rc::new);
        cache.push((of, tag, day, value.clone()));
        value
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persian_and_islamic_dates_match_known_days() {
        let p = compute(Calendar::Persian, Date::new(2026, 5, 14)).unwrap();
        assert_eq!((p.number.as_str(), p.year.as_str(), p.full.as_str()), ("24", "1405", "24 Ordibehesht"));
        let i = compute(Calendar::Islamic, Date::new(2026, 5, 14)).unwrap();
        assert_eq!(i.number, "27");
        assert!(persian(Date::new(2025, 3, 20)).is_some());
    }

    #[test]
    fn vietnamese_delegates_to_core_and_unknown_calendars_are_empty() {
        let v = compute(Calendar::Vietnamese, Date::new(2026, 5, 17)).unwrap();
        assert_eq!(v.full, "1/4");
        assert!(compute(Calendar::Hebrew, Date::new(2026, 5, 14)).is_none());
        assert!(compute(Calendar::Off, Date::new(2026, 5, 14)).is_none());
    }
}

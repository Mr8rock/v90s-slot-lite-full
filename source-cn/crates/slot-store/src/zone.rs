use crate::stamp::{civil_from_days, days_from_civil, days_in_month};

const DAY: i64 = 86_400;
const HOUR: i64 = 3600;

#[derive(Copy, Clone)]
enum Summer {
    None,
    Us,
    Eu,
    Au,
    Nz,
}

struct City {
    name: &'static str,
    id: &'static str,
    std_min: i64,
    summer: Summer,
}

const fn city(name: &'static str, id: &'static str, std_min: i64, summer: Summer) -> City {
    City {
        name,
        id,
        std_min,
        summer,
    }
}

const CITIES: [City; 50] = [
    city("帕果帕果", "Pacific/Pago_Pago", -660, Summer::None),
    city("檀香山", "Pacific/Honolulu", -600, Summer::None),
    city("安克雷奇", "America/Anchorage", -540, Summer::Us),
    city("洛杉矶", "America/Los_Angeles", -480, Summer::Us),
    city("丹佛", "America/Denver", -420, Summer::Us),
    city("凤凰城", "America/Phoenix", -420, Summer::None),
    city("芝加哥", "America/Chicago", -360, Summer::Us),
    city("墨西哥城", "America/Mexico_City", -360, Summer::None),
    city("纽约", "America/New_York", -300, Summer::Us),
    city("波哥大", "America/Bogota", -300, Summer::None),
    city("哈利法克斯", "America/Halifax", -240, Summer::Us),
    city("加拉加斯", "America/Caracas", -240, Summer::None),
    city("圣约翰斯", "America/St_Johns", -210, Summer::Us),
    city("圣保罗", "America/Sao_Paulo", -180, Summer::None),
    city(
        "布宜诺斯艾利斯",
        "America/Argentina/Buenos_Aires",
        -180,
        Summer::None,
    ),
    city("亚速尔群岛", "Atlantic/Azores", -60, Summer::Eu),
    city("协调世界时", "Etc/UTC", 0, Summer::None),
    city("伦敦", "Europe/London", 0, Summer::Eu),
    city("雷克雅未克", "Atlantic/Reykjavik", 0, Summer::None),
    city("巴黎", "Europe/Paris", 60, Summer::Eu),
    city("柏林", "Europe/Berlin", 60, Summer::Eu),
    city("拉各斯", "Africa/Lagos", 60, Summer::None),
    city("雅典", "Europe/Athens", 120, Summer::Eu),
    city("约翰内斯堡", "Africa/Johannesburg", 120, Summer::None),
    city("伊斯坦布尔", "Europe/Istanbul", 180, Summer::None),
    city("莫斯科", "Europe/Moscow", 180, Summer::None),
    city("内罗毕", "Africa/Nairobi", 180, Summer::None),
    city("德黑兰", "Asia/Tehran", 210, Summer::None),
    city("迪拜", "Asia/Dubai", 240, Summer::None),
    city("喀布尔", "Asia/Kabul", 270, Summer::None),
    city("卡拉奇", "Asia/Karachi", 300, Summer::None),
    city("新德里", "Asia/Kolkata", 330, Summer::None),
    city("加德满都", "Asia/Kathmandu", 345, Summer::None),
    city("达卡", "Asia/Dhaka", 360, Summer::None),
    city("仰光", "Asia/Yangon", 390, Summer::None),
    city("曼谷", "Asia/Bangkok", 420, Summer::None),
    city("雅加达", "Asia/Jakarta", 420, Summer::None),
    city("新加坡", "Asia/Singapore", 480, Summer::None),
    city("香港", "Asia/Hong_Kong", 480, Summer::None),
    city("北京", "Asia/Shanghai", 480, Summer::None),
    city("珀斯", "Australia/Perth", 480, Summer::None),
    city("东京", "Asia/Tokyo", 540, Summer::None),
    city("首尔", "Asia/Seoul", 540, Summer::None),
    city("阿德莱德", "Australia/Adelaide", 570, Summer::Au),
    city("达尔文", "Australia/Darwin", 570, Summer::None),
    city("悉尼", "Australia/Sydney", 600, Summer::Au),
    city("布里斯班", "Australia/Brisbane", 600, Summer::None),
    city("奥克兰", "Pacific/Auckland", 720, Summer::Nz),
    city("汤加", "Pacific/Tongatapu", 780, Summer::None),
    city("基里蒂马蒂", "Pacific/Kiritimati", 840, Summer::None),
];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Zone(usize);

impl Default for Zone {
    fn default() -> Self {
        Zone::parse("Etc/UTC").unwrap_or(Zone(0))
    }
}

impl Zone {
    pub const ALL: [Zone; CITIES.len()] = {
        let mut all = [Zone(0); CITIES.len()];
        let mut i = 0;
        while i < all.len() {
            all[i] = Zone(i);
            i += 1;
        }
        all
    };

    pub fn parse(id: &str) -> Option<Zone> {
        CITIES.iter().position(|c| c.id == id).map(Zone)
    }

    pub fn for_offset(offset_min: i64, utc: i64) -> Zone {
        Zone::ALL
            .into_iter()
            .min_by_key(|z| (z.offset_min(utc) - offset_min).abs())
            .unwrap_or_default()
    }

    pub fn name(self) -> &'static str {
        CITIES[self.0].name
    }

    pub fn id(self) -> &'static str {
        CITIES[self.0].id
    }

    pub fn east(self) -> Zone {
        Zone((self.0 + 1) % CITIES.len())
    }

    pub fn west(self) -> Zone {
        Zone((self.0 + CITIES.len() - 1) % CITIES.len())
    }

    pub fn offset_min(self, utc: i64) -> i64 {
        let c = &CITIES[self.0];
        let summer = match c.summer {
            Summer::None => false,
            Summer::Us => us_summer(utc, c.std_min),
            Summer::Eu => eu_summer(utc, c.std_min),
            Summer::Au => {
                let y = year(utc, c.std_min);
                let ends = sunday(y, 4, 1) * DAY + 2 * HOUR - c.std_min * 60;
                let starts = sunday(y, 10, 1) * DAY + 2 * HOUR - c.std_min * 60;
                utc < ends || utc >= starts
            }
            Summer::Nz => {
                let y = year(utc, c.std_min);
                let ends = sunday(y, 4, 1) * DAY + 2 * HOUR - c.std_min * 60;
                let starts = last_sunday(y, 9) * DAY + 2 * HOUR - c.std_min * 60;
                utc < ends || utc >= starts
            }
        };
        c.std_min + if summer { 60 } else { 0 }
    }

    pub fn local(self, utc: i64) -> i64 {
        utc + self.offset_min(utc) * 60
    }

    pub fn utc(self, local: i64) -> i64 {
        let guess = local - self.offset_min(local - CITIES[self.0].std_min * 60) * 60;
        local - self.offset_min(guess) * 60
    }
}

fn us_summer(utc: i64, std_min: i64) -> bool {
    let y = year(utc, std_min);
    let starts = sunday(y, 3, 2) * DAY + 2 * HOUR - std_min * 60;
    let ends = sunday(y, 11, 1) * DAY + 2 * HOUR - (std_min + 60) * 60;
    (starts..ends).contains(&utc)
}

fn eu_summer(utc: i64, std_min: i64) -> bool {
    let y = year(utc, std_min);
    let starts = last_sunday(y, 3) * DAY + HOUR;
    let ends = last_sunday(y, 10) * DAY + HOUR;
    (starts..ends).contains(&utc)
}

fn year(utc: i64, std_min: i64) -> i64 {
    civil_from_days((utc + std_min * 60).div_euclid(DAY)).0
}

fn weekday(days: i64) -> i64 {
    (days + 4).rem_euclid(7)
}

fn sunday(y: i64, m: i64, nth: i64) -> i64 {
    let first = days_from_civil(y, m, 1);
    first + (7 - weekday(first)) % 7 + 7 * (nth - 1)
}

fn last_sunday(y: i64, m: i64) -> i64 {
    let last = days_from_civil(y, m, days_in_month(y, m));
    last - weekday(last)
}

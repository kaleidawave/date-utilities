use date_utilities::{Instant, Year};

fn main() {
    let now = Instant::now_local();
    let year = now.year();
    println!("\u{1b}[42m{year:^28}\u{1b}[0m");

    let cur = Instant::utc_start_of_year(year);
    // let days = count_of_days_in_year(year);
    println!("\u{1b}[42m MON TUE WED THU FRI SAT SUN\u{1b}[0m");
    let mut idx: u64 = cur.day_of_week() as u64;
    for _ in 0..cur.day_of_week() {
        print!("    ");
    }

    let (_, today_month_idx, today_day_of_month) = now.month();

    let year = Year::new(year as u32);
    for (month_idx, month) in year.months().enumerate() {
        for day_of_month in 0..month.days {
            let day_of_month = day_of_month + 1;
            if idx % 7 == 0 {
                let week = idx / 7;
                print!(" \u{1b}[42m {week:>2} \u{1b}[0m");
                if (2..=8).contains(&day_of_month) {
                    print!(" \u{1b}[42m {buf} \u{1b}[0m", buf = month.name);
                }
                println!();
            }
            if today_month_idx == month_idx as u64 && today_day_of_month as u8 == day_of_month {
                print!("\u{1b}[42m {day_of_month:>2} \u{1b}[0m");
            } else if month_idx % 2 == 0 {
                print!("\u{1b}[41m {day_of_month:>2} \u{1b}[0m");
            } else {
                print!("\u{1b}[44m {day_of_month:>2} \u{1b}[0m");
            }
            idx += 1;
        }
    }
    println!();
}

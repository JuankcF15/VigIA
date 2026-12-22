#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateQuality {
    Exact,
    MonthOnly,
    Invalid,
    Missing,
}

pub fn clean(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

pub fn normalize_placeholder(value: Option<&str>) -> Option<&str> {
    clean(value).filter(|value| !is_placeholder(value))
}

pub fn is_placeholder(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "no definido"
            | "no adjudicado"
            | "no aplica"
            | "no disponible"
            | "confidencial"
            | "confidential"
            | "n/a"
            | "na"
            | "null"
            | "none"
            | "0"
    )
}

pub fn has_invalid_provider(values: &[Option<&str>]) -> bool {
    let present = values.iter().filter_map(|value| clean(*value));
    let mut found = false;
    let mut valid = false;
    for value in present {
        found = true;
        if normalize_placeholder(Some(value)).is_some() {
            valid = true;
        }
    }
    found && !valid
}

pub fn is_valid_amount(value: Option<f64>) -> bool {
    value.is_none_or(|value| value.is_finite() && value >= 0.0)
}

pub fn date_quality(value: Option<&str>) -> DateQuality {
    let Some(value) = clean(value) else {
        return DateQuality::Missing;
    };
    if is_month_only(value) {
        return DateQuality::MonthOnly;
    }
    if is_iso_date_or_datetime(value) {
        DateQuality::Exact
    } else {
        DateQuality::Invalid
    }
}

pub fn is_iso_date_or_datetime(value: &str) -> bool {
    let value = value.trim();
    if value.len() == 10 {
        return valid_date_parts(value);
    }
    let Some((date, time_and_zone)) = value.split_once('T') else {
        return false;
    };
    if !valid_date_parts(date) {
        return false;
    }
    let time = time_and_zone
        .split_once('Z')
        .map(|(time, _)| time)
        .or_else(|| time_and_zone.split_once('+').map(|(time, _)| time))
        .or_else(|| {
            time_and_zone
                .get(8..)
                .filter(|suffix| suffix.starts_with('-'))
                .and_then(|_| time_and_zone.split_once('-').map(|(time, _)| time))
        })
        .unwrap_or(time_and_zone);
    let mut parts = time.split(':');
    let (Some(hour), Some(minute), Some(second)) = (parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if parts.next().is_some() || !all_digits(hour) || !all_digits(minute) {
        return false;
    }
    let second = second.split('.').next().unwrap_or_default();
    all_digits(second)
        && hour.parse::<u8>().is_ok_and(|value| value < 24)
        && minute.parse::<u8>().is_ok_and(|value| value < 60)
        && second.parse::<u8>().is_ok_and(|value| value < 60)
}

fn is_month_only(value: &str) -> bool {
    matches!(
        value.to_ascii_lowercase().as_str(),
        "enero"
            | "febrero"
            | "marzo"
            | "abril"
            | "mayo"
            | "junio"
            | "julio"
            | "agosto"
            | "septiembre"
            | "setiembre"
            | "octubre"
            | "noviembre"
            | "diciembre"
    )
}

fn valid_date_parts(value: &str) -> bool {
    let mut parts = value.split('-');
    let (Some(year), Some(month), Some(day)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if parts.next().is_some()
        || year.len() != 4
        || month.len() != 2
        || day.len() != 2
        || !all_digits(year)
        || !all_digits(month)
        || !all_digits(day)
    {
        return false;
    }
    let year = year.parse::<u16>().ok();
    let month = month.parse::<u8>().ok();
    let day = day.parse::<u8>().ok();
    let (Some(year), Some(month), Some(day)) = (year, month, day) else {
        return false;
    };
    if !(1..=12).contains(&month) || day == 0 {
        return false;
    }
    let days_in_month = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    day <= days_in_month
}

fn all_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

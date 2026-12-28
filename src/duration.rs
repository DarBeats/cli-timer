use std::time::Duration;

#[derive(Debug, PartialEq)]
pub enum ParseError {
    EmptyString,
    UnknownUnit,
    NoUnit,
    InvalidInteger,
    ZeroDuration,
}

pub fn parse_duration(duration: &str) -> Result<Duration, ParseError> {
    if duration.is_empty() {
        return Err(ParseError::EmptyString);
    }

    let mut total: u64 = 0;
    let mut chars = duration.chars().peekable();

    if !chars.peek().is_some_and(|c| c.is_ascii_digit()) {
        return Err(ParseError::InvalidInteger);
    }

    while let Some(&_) = chars.peek() {
        let mut num: u64 = 0;
        while let Some(&c) = chars.peek() {
            if !c.is_ascii_digit() {
                break;
            }
            if let Some(d) = c.to_digit(10) {
                num = num * 10 + d as u64;
            }
            chars.next();
        }

        match chars.next() {
            Some('h') => total += num * 3600,
            Some('m') => total += num * 60,
            Some('s') => total += num,
            Some(_) => return Err(ParseError::UnknownUnit),
            None => return Err(ParseError::NoUnit),
        };
    }

    if total == 0 {
        return Err(ParseError::ZeroDuration);
    }

    Ok(Duration::from_secs(total))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse_test() {
        assert_eq!(parse_duration("15s"), Ok(Duration::from_secs(15)));
        assert_eq!(parse_duration("90s"), Ok(Duration::from_secs(90)));
        assert_eq!(parse_duration("10m"), Ok(Duration::from_secs(600)));
        assert_eq!(parse_duration("20m30s"), Ok(Duration::from_secs(1230)));
        assert_eq!(parse_duration("1h15s"), Ok(Duration::from_secs(3615)));
        assert_eq!(parse_duration("2h30m"), Ok(Duration::from_secs(9000)));
        assert_eq!(parse_duration("1h1m1s"), Ok(Duration::from_secs(3661)));

        assert_eq!(parse_duration("1h1h"), Ok(Duration::from_secs(7200)));
        assert_eq!(parse_duration("3s2m"), Ok(Duration::from_secs(123)));

        assert_eq!(parse_duration(""), Err(ParseError::EmptyString));
        assert_eq!(parse_duration("30a"), Err(ParseError::UnknownUnit));
        assert_eq!(parse_duration("s"), Err(ParseError::InvalidInteger));
        assert_eq!(parse_duration("qws"), Err(ParseError::InvalidInteger));
        assert_eq!(parse_duration("0s"), Err(ParseError::ZeroDuration));
        assert_eq!(parse_duration("0"), Err(ParseError::NoUnit));
        assert_eq!(parse_duration("2m30"), Err(ParseError::NoUnit));
        assert_eq!(parse_duration("1hq"), Err(ParseError::UnknownUnit));
    }
}

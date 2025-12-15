pub fn parse_timer(set_timer: String) -> Result<u64, &'static str> {
    let mut seconds: u64 = 0;

    if set_timer == "now" {
        return Ok(seconds);
    }

    let (value, unit) = set_timer.trim().split_at(set_timer.len() - 1);
    if value.is_empty() {
        return Err("Invalid parameter for <time>");
    }
    if value.starts_with('0') && value != "0" {
        return Err("Invalid parameter for <time>");
    }

    let number: u64 = match value.parse::<u64>() {
        Ok(value_to_num) => value_to_num,
        Err(_) => return Err("Invalid parameter for <time> or maximum time exceeded"),
    };

    let unit_in_seconds: u64 = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        _ => return Err("Invalid parameter for <time>"),
    };

    if number > std::u64::MAX / unit_in_seconds {
        return Err("Maximum time exceeded");
    }
    seconds += number * unit_in_seconds;
    Ok(seconds)
}
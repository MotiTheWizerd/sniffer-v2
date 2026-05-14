use std::time::{Duration, SystemTime};

pub fn tcp_flag_names(flags: u8) -> Vec<&'static str> {
    let mut names = Vec::new();
    if flags & 0x01 != 0 {
        names.push("FIN");
    }
    if flags & 0x02 != 0 {
        names.push("SYN");
    }
    if flags & 0x04 != 0 {
        names.push("RST");
    }
    if flags & 0x08 != 0 {
        names.push("PSH");
    }
    if flags & 0x10 != 0 {
        names.push("ACK");
    }
    if flags & 0x20 != 0 {
        names.push("URG");
    }
    if flags & 0x40 != 0 {
        names.push("ECE");
    }
    if flags & 0x80 != 0 {
        names.push("CWR");
    }
    names
}

pub fn tcp_flags(flags: u8) -> String {
    let names = tcp_flag_names(flags);
    if names.is_empty() {
        "-".to_string()
    } else {
        names.join(",")
    }
}

pub fn format_timestamp(now: SystemTime) -> String {
    let since_epoch = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(Duration::ZERO);
    let secs = since_epoch.as_secs() % 86_400;
    let millis = since_epoch.subsec_millis();
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60,
        millis
    )
}

pub fn print_hex_preview(data: &[u8], max_bytes: usize) {
    let preview_len = data.len().min(max_bytes);
    if preview_len == 0 {
        return;
    }

    print!("          payload[{}]:", preview_len);
    for byte in &data[..preview_len] {
        print!(" {byte:02x}");
    }
    if data.len() > preview_len {
        print!(" ...");
    }
    println!();
}

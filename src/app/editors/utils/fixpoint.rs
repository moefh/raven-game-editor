pub struct FixpointHexFormatter {
    unsigned: bool,
    int_digits: u8,
    frac_digits: u8,
}

impl FixpointHexFormatter {
    pub fn new(unsigned: bool, int_digits: u8, frac_digits: u8) -> Self {
        FixpointHexFormatter {
            unsigned,
            int_digits,
            frac_digits,
        }
    }

    pub fn format(&self, n: i64) -> String {
        let mut val = String::new();
        if n < 0 { val.push('-'); }
        let n = n.unsigned_abs();

        let int_digits = (((64 - n.leading_zeros()).div_ceil(4) as u8).saturating_sub(self.frac_digits)).max(self.int_digits);
        for i in (0..int_digits).rev() {
            let digit = (n >> (4*(self.frac_digits + i))) & 0x0f;
            val.push(char::from_digit(digit as u32, 16).unwrap_or('?'));
        }

        val.push('.');

        for i in (0..self.frac_digits).rev() {
            let digit = (n >> (4*i)) & 0x0f;
            val.push(char::from_digit(digit as u32, 16).unwrap_or('?'));
        }

        val
    }

    fn hex_digit(b: u8) -> Option<i64> {
        match b {
            b'0' => { Some(0) }
            b'1' => { Some(1) }
            b'2' => { Some(2) }
            b'3' => { Some(3) }
            b'4' => { Some(4) }
            b'5' => { Some(5) }
            b'6' => { Some(6) }
            b'7' => { Some(7) }
            b'8' => { Some(8) }
            b'9' => { Some(9) }
            b'a' | b'A' => { Some(10) }
            b'b' | b'B' => { Some(11) }
            b'c' | b'C' => { Some(12) }
            b'd' | b'D' => { Some(13) }
            b'e' | b'E' => { Some(14) }
            b'f' | b'F' => { Some(15) }
            _ => { None }
        }
    }

    pub fn parse(&self, val: &str) -> Option<i64> {
        let mut n = 0;
        let mut started = false;
        let mut got_dot = false;
        let mut frac_digits = 0;
        let mut negative = false;
        for &b in val.as_bytes() {
            if ! started { if b == b' ' { continue; } started = true; }
            if b == b'-' { if self.unsigned { return None; } negative = true; continue; }
            if b == b'.' { if got_dot { return None; } got_dot = true; continue; }
            if got_dot { frac_digits += 1; }
            n = (n << 4) | Self::hex_digit(b)?;
            if frac_digits == self.frac_digits { break; }
        }
        if frac_digits < self.frac_digits {
            n <<= 4 * (self.frac_digits - frac_digits);
        }

        Some(if negative { -n } else { n })
    }
}

pub const BASES: [u32; 4] = [10, 16, 2, 8];
pub fn show(n: u64, base: u32) -> String {
    match base {
        16 => format!("{n:X}"),
        8 => format!("{n:o}"),
        2 => format!("{n:b}"),
        _ => n.to_string(),
    }
}
pub fn eval(s: &str, base: u32, width: u32) -> Option<u64> {
    if s.len() > 512 {
        return None;
    }
    let mask = u64::MAX >> (64 - width);
    let s = s.trim();
    if s.starts_with('(')
        && s.ends_with(')')
        && s.chars()
            .take(s.chars().count() - 1)
            .scan(0, |d, c| {
                *d += i32::from(c == '(') - i32::from(c == ')');
                Some(*d)
            })
            .all(|d| d > 0)
    {
        return eval(&s[1..s.len() - 1], base, width);
    }
    for ops in ["|↓", "⊕", "&", "≪≫", "+-−", "×÷*/%"] {
        let mut depth = 0;
        for (i, c) in s.char_indices().rev() {
            if c == ')' {
                depth += 1
            }
            if c == '(' {
                depth -= 1
            }
            if depth != 0 || !ops.contains(c) || i == 0 {
                continue;
            }
            let a = eval(&s[..i], base, width)?;
            let b = eval(&s[i + c.len_utf8()..], base, width)?;
            return Some(
                mask & match c {
                    '↓' => !(a | b),
                    '|' => a | b,
                    '&' => a & b,
                    '⊕' => a ^ b,
                    '+' => a.wrapping_add(b),
                    '-' | '−' => a.wrapping_sub(b),
                    '×' | '*' => a.wrapping_mul(b),
                    '÷' | '/' => a.checked_div(b)?,
                    '%' => a.checked_rem(b)?,
                    '≪' | '≫' if b >= width.into() => 0,
                    '≪' => a << b,
                    '≫' => a >> b,
                    _ => return None,
                },
            );
        }
    }
    if let Some(rest) = s.strip_prefix('~') {
        return Some(!eval(rest, base, width)? & mask);
    }
    if let Some(rest) = s.strip_prefix(['-', '−']) {
        return Some(eval(rest, base, width)?.wrapping_neg() & mask);
    }
    u64::from_str_radix(s, base).ok().map(|n| n & mask)
}
#[test]
fn words() {
    assert_eq!(eval("FFFFFFFFFFFFFFFF", 16, 64), Some(u64::MAX));
    assert_eq!(eval("FF+1", 16, 8), Some(0));
    assert_eq!(eval("(101|10)≪1", 2, 8), Some(14));
    assert_eq!(eval("1↓2", 10, 8), Some(252));
    assert_eq!(eval("~0", 10, 16), Some(65535));
    assert_eq!(eval("3/0", 10, 64), None);
}

use crate::PadKey;
pub const MODES: [&str; 6] = [
    "Basic",
    "Advanced",
    "Financial",
    "Programming",
    "Keyboard",
    "Conversion",
];
pub const FIN: [(&str, &str); 11] = [
    ("Ctrm", "rate, future, present"),
    ("Ddb", "cost, salvage, life, period"),
    ("Fv", "payment, rate, periods"),
    ("Gpm", "cost, margin"),
    ("Pmt", "principal, rate, periods"),
    ("Pv", "payment, rate, periods"),
    ("Rate", "future, present, periods"),
    ("Sln", "cost, salvage, life"),
    ("Syd", "cost, salvage, life, period"),
    ("Term", "payment, rate, future"),
    ("Currency conversion", "amount, exchange rate"),
];
pub fn layout(mode: usize, inv: bool, deg: bool, base: usize, width: usize) -> Vec<PadKey> {
    let mut keys = vec![];
    let mut add = |row: i32, col: f32, span: f32, text: &str| {
        let numeric = text.len() == 1 && text.as_bytes()[0].is_ascii_digit();
        let enabled = mode != 3
            || text.len() != 1
            || !text.as_bytes()[0].is_ascii_hexdigit()
            || text == "C" && row == 0
            || text
                .chars()
                .next()
                .unwrap()
                .is_digit(crate::bits::BASES[base]);
        keys.push(PadKey {
            row,
            col,
            span,
            caption: text.into(),
            tall: text == "=",
            numeric,
            enabled,
        });
    };
    if mode == 4 {
        return keys;
    }
    if mode == 5 {
        for (i, s) in [
            "C", "⇅", "⌫", "7", "8", "9", "4", "5", "6", "1", "2", "3", "0", ".", "±",
        ]
        .iter()
        .enumerate()
        {
            add(i as i32 / 3, (i % 3) as f32, 1., s)
        }
        return keys;
    }
    let off = if mode == 0 { 0. } else { 5. };
    let common = [
        "C", "x²", "√", "÷", "mod", "7", "8", "9", "×", "%", "4", "5", "6", "−", "( )", "1", "2",
        "3", "+", "=", "0", ".", "x ▾", "f(x) ▾",
    ];
    for (i, s) in common.iter().enumerate() {
        if mode == 3 && i == 4 {
            add(0, 9., 1., "%");
            continue;
        }
        if mode == 3 && i == 9 {
            add(1, 9., 1., "±");
            continue;
        }
        if mode == 3 && i == 23 {
            add(4, 8., 1., "Ans");
            continue;
        }
        if mode == 3 && i % 5 < 3 {
            if i == 0 {
                add(0, 5., 1., "AC");
                add(0, 6., 1., "~");
                add(0, 7., 1., "⌫")
            }
            continue;
        }
        add(i as i32 / 5, off + (i % 5) as f32, 1., s);
    }
    match mode {
        1 | 2 => {
            let mut adv = [
                "⇧⁻¹", "x²", "xʸ", "conj", "x⁻¹", "sin", "sinh", "logᵧ", "arg", "round", "cos",
                "cosh", "log", "Re", "|x|", "tan", "tanh", "ln", "Im", "x!", "Deg", "π", "e", "i",
                ",",
            ];
            if inv {
                adv[..4].copy_from_slice(&["⇧", "√", "xʸ", "conj"]);
                adv[5] = "asin";
                adv[6] = "asinh";
                adv[10] = "acos";
                adv[11] = "acosh";
                adv[15] = "atan";
                adv[16] = "atanh"
            }
            if !deg {
                adv[20] = "Rad"
            }
            if mode == 2 {
                adv[3] = if inv { "exp" } else { "log" };
                adv[4] = ",";
            }
            for (i, s) in adv.iter().take(if mode == 1 { 25 } else { 5 }).enumerate() {
                add(i as i32 / 5, (i % 5) as f32, 1., s)
            }
            if mode == 2 {
                for (i, (s, _)) in FIN.iter().enumerate() {
                    add(
                        1 + i as i32 / 3,
                        (i % 3) as f32 * 5. / 3.,
                        if i == 10 { 10. / 3. } else { 5. / 3. },
                        s,
                    )
                }
            }
        }
        3 => {
            for (i, s) in [
                "&", "|", "⊕", "NOR", "≪", "≫", "ROL", "ROR", "Ones", "Zeros",
            ]
            .iter()
            .enumerate()
            {
                add(i as i32 / 2, (i % 2) as f32, 1., s)
            }
            add(
                0,
                2.,
                3.,
                ["Decimal ▾", "Hexadecimal ▾", "Binary ▾", "Octal ▾"][base],
            );
            add(
                1,
                2.,
                3.,
                ["64-bit ▾", "32-bit ▾", "16-bit ▾", "8-bit ▾"][width],
            );
            for (i, s) in ["A", "B", "C", "D", "E", "F"].iter().enumerate() {
                add(2 + i as i32 / 3, 2. + (i % 3) as f32, 1., s)
            }
            add(4, 2., 3., "Reverse bits");
            for (i, s) in ["7", "8", "9", "4", "5", "6", "1", "2", "3"]
                .iter()
                .enumerate()
            {
                add(1 + i as i32 / 3, 5. + (i % 3) as f32, 1., s)
            }
            add(4, 5., 3., "0");
        }
        _ => {}
    }
    keys
}

pub fn guidance(text: &str) -> Option<String> {
    let (function, rest) = text.split_once('(')?;
    if rest.matches(')').count() > rest.matches('(').count() {
        return None;
    }
    FIN.iter().find_map(|(key, args)| {
        let name = if *key == "Currency conversion" {
            "fx"
        } else {
            key
        };
        function
            .eq_ignore_ascii_case(name)
            .then(|| format!("{function}({args})"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn argument_hints() {
        assert_eq!(
            guidance("pmt(1200,1%,"),
            Some("pmt(principal, rate, periods)".into())
        );
        assert_eq!(guidance("fx(10,"), Some("fx(amount, exchange rate)".into()));
        assert_eq!(guidance("fv(10,1%,2)"), None);
    }
    #[test]
    fn keys_do_not_overlap() {
        for mode in 0..MODES.len() {
            let keys = layout(mode, false, true, 0, 0);
            let columns = match mode {
                0 => 5.,
                5 => 3.,
                _ => 10.,
            };
            let mut area = 0.;
            for (i, a) in keys.iter().enumerate() {
                let end = a.row + if a.tall { 2 } else { 1 };
                area += a.span * (end - a.row) as f32;
                assert!(a.col >= 0. && a.col + a.span <= columns + 0.001 && end <= 5);
                for b in &keys[..i] {
                    assert!(
                        b.row >= end
                            || a.row >= b.row + if b.tall { 2 } else { 1 }
                            || a.col + a.span <= b.col + 0.001
                            || b.col + b.span <= a.col + 0.001
                    );
                }
            }
            let expected = if mode == 4 { 0. } else { columns * 5. };
            assert!((area - expected).abs() < 0.001);
        }
    }
}

use num_complex::Complex64 as N;
type Result<T> = std::result::Result<T, &'static str>;
const BAD: &str = "Check expression";
pub fn number(x: f64) -> String {
    if x == 0. {
        return "0".into();
    }
    if !(1e-9..1e14).contains(&x.abs()) {
        return format!("{x:.12e}");
    }
    format!(
        "{x:.p$}",
        p = (13. - x.abs().log10().floor()).max(1.) as usize
    )
    .trim_end_matches('0')
    .trim_end_matches('.')
    .into()
}
pub fn eval(s: &str, deg: bool) -> Result<String> {
    if s.len() > 512 {
        return Err("Expression too long");
    }
    let mut p = Parser { s: s.trim(), deg };
    let v = p.expr(0)?;
    if !p.s.is_empty() {
        return Err(BAD);
    }
    if !v.is_finite() {
        return Err("Undefined result");
    }
    Ok(if v.im == 0. {
        number(v.re)
    } else if v.re == 0. {
        format!("{}×i", number(v.im))
    } else {
        format!(
            "({}{}{}×i)",
            number(v.re),
            if v.im < 0. { "" } else { "+" },
            number(v.im)
        )
    })
}
struct Parser<'a> {
    s: &'a str,
    deg: bool,
}
impl Parser<'_> {
    fn eat(&mut self, t: &str) -> bool {
        self.s = self.s.trim_start();
        if let Some(s) = self.s.strip_prefix(t) {
            self.s = s.trim_start();
            true
        } else {
            false
        }
    }
    fn expr(&mut self, min: u8) -> Result<N> {
        let mut v = if self.eat("-") || self.eat("−") {
            -self.expr(3)?
        } else if self.eat("+") {
            self.expr(3)?
        } else if self.eat("(") {
            let x = self.expr(0)?;
            if !self.eat(")") {
                return Err("Missing )");
            }
            x
        } else if self.eat("π") {
            std::f64::consts::PI.into()
        } else if self.s.starts_with(|c: char| c.is_ascii_alphabetic()) {
            let n = self
                .s
                .find(|c: char| !c.is_ascii_alphanumeric())
                .unwrap_or(self.s.len());
            let (name, s) = self.s.split_at(n);
            self.s = s;
            match name {
                "e" => std::f64::consts::E.into(),
                "i" => N::i(),
                "pi" => std::f64::consts::PI.into(),
                _ => {
                    if !self.eat("(") {
                        return Err(BAD);
                    }
                    let mut args = vec![self.expr(0)?];
                    while self.eat(",") {
                        args.push(self.expr(0)?)
                    }
                    if !self.eat(")") {
                        return Err("Missing )");
                    }
                    apply(name, &args, self.deg)?
                }
            }
        } else {
            let mut n = self
                .s
                .bytes()
                .take_while(|b| b.is_ascii_digit() || *b == b'.')
                .count();
            if n == 0 {
                return Err(BAD);
            }
            if matches!(self.s.as_bytes().get(n), Some(b'e' | b'E')) {
                let start =
                    n + 1 + usize::from(matches!(self.s.as_bytes().get(n + 1), Some(b'+' | b'-')));
                let len = self.s[start..]
                    .bytes()
                    .take_while(u8::is_ascii_digit)
                    .count();
                if len > 0 {
                    n = start + len
                }
            }
            let x = self.s[..n].parse::<f64>().map_err(|_| BAD)?;
            self.s = &self.s[n..];
            N::from(x)
        };
        loop {
            self.s = self.s.trim_start();
            if self.eat("!") {
                if v.im != 0. || v.re.fract() != 0. || !(0.0..=170.).contains(&v.re) {
                    return Err("Factorial requires 0…170");
                }
                v = (1..=v.re as u32).map(f64::from).product::<f64>().into();
                continue;
            }
            if self.eat("%") {
                v /= 100.;
                continue;
            }
            let Some(c) = self.s.chars().next() else {
                break;
            };
            let op = if self.s.starts_with("mod") {
                "mod"
            } else {
                &self.s[..c.len_utf8()]
            };
            let prec = match op {
                "+" | "-" | "−" => 1,
                "*" | "×" | "/" | "÷" | "mod" | "(" | "π" | "i" | "e" => 2,
                "^" => 4,
                _ => break,
            };
            if prec < min {
                break;
            }
            if !matches!(op, "(" | "π" | "i" | "e") {
                self.s = &self.s[op.len()..]
            }
            let b = self.expr(prec + u8::from(op != "^"))?;
            v = match op {
                "+" => v + b,
                "-" | "−" => v - b,
                "/" | "÷" | "mod" if b == N::default() => return Err("Cannot divide by zero"),
                "/" | "÷" => v / b,
                "mod" if b.im == 0. && v.im == 0. => N::from(v.re % b.re),
                "mod" => return Err(BAD),
                "^" if b.im == 0. && b.re.fract() == 0. && b.re.abs() < 100000. => {
                    v.powi(b.re as i32)
                }
                "^" => v.powc(b),
                _ => v * b,
            };
        }
        Ok(v)
    }
}
fn apply(name: &str, args: &[N], deg: bool) -> Result<N> {
    let mut x = args[0];
    if x.im == 0. {
        x.im = 0.
    }
    let k = if deg { std::f64::consts::PI / 180. } else { 1. };
    if args.len() == 1 {
        return Ok(match name {
            "sin" => (x * k).sin(),
            "cos" => (x * k).cos(),
            "tan" => (x * k).tan(),
            "asin" => x.asin() / k,
            "acos" => x.acos() / k,
            "atan" => x.atan() / k,
            "sinh" => x.sinh(),
            "cosh" => x.cosh(),
            "tanh" => x.tanh(),
            "asinh" => x.asinh(),
            "acosh" => x.acosh(),
            "atanh" => x.atanh(),
            "ln" => x.ln(),
            "log" => x.log(10.),
            "log2" => x.log(2.),
            "sqrt" => x.sqrt(),
            "exp" => x.exp(),
            "abs" => x.norm().into(),
            "arg" => (x.arg() / k).into(),
            "conj" => x.conj(),
            "re" => x.re.into(),
            "im" => x.im.into(),
            "floor" => x.re.floor().into(),
            "ceil" => x.re.ceil().into(),
            "round" => x.re.round().into(),
            _ => return Err("Check function arguments"),
        });
    }
    if args.iter().any(|a| a.im != 0.) {
        return Err(BAD);
    }
    let values = args.iter().map(|x| x.re).collect::<Vec<_>>();
    // Rates are fractions per period. Payments are end-of-period amounts.
    Ok(N::from(match (name, values.as_slice()) {
        ("log", [a, b]) => a.log(*b),
        ("fx", [amount, rate]) if *rate > 0. => amount * rate,
        ("gpm", [cost, margin]) if *margin < 1. => cost / (1. - margin),
        ("sln", [cost, salvage, life]) if *life > 0. => (cost - salvage) / life,
        ("syd", [cost, salvage, n, t]) if *t >= 1. && t <= n => {
            (cost - salvage) * (n - t + 1.) * 2. / (n * (n + 1.))
        }
        ("ddb", [cost, salvage, n, t]) if *t >= 1. && t <= n && t.fract() == 0. => {
            let book = cost * (1. - 2. / n).max(0.).powf(t - 1.);
            (book * 2. / n).min(book - salvage).max(0.)
        }
        ("rate", [fv, pv, n]) if *n > 0. => (fv / pv).powf(1. / n) - 1.,
        ("ctrm", [rate, fv, pv]) => (fv / pv).ln() / rate.ln_1p(),
        ("term", [pmt, r, fv]) => {
            if *r == 0. {
                fv / pmt
            } else {
                (fv * r / pmt).ln_1p() / r.ln_1p()
            }
        }
        (f, [a, r, n]) if *n > 0. && *r > -1. => {
            let growth = n * r.ln_1p();
            let factor = if *r == 0. { *n } else { growth.exp_m1() / r };
            match f {
                "fv" => a * factor,
                "pv" => a * factor / growth.exp(),
                "pmt" => a * growth.exp() / factor,
                _ => return Err(BAD),
            }
        }
        _ => return Err("Check function arguments"),
    }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arithmetic() {
        for (s, r) in [
            ("30×5", "150"),
            ("150÷15", "10"),
            ("10×9.8", "98"),
            ("98−80", "18"),
            ("2^3^2", "512"),
            ("-2^2", "-4"),
            ("5! mod 7", "1"),
            ("50%", "0.5"),
            ("sin(30)", "0.5"),
            ("sqrt(-1)", "1×i"),
            ("i×i", "-1"),
            ("2(3+4)", "14"),
            ("0.1+0.2", "0.3"),
            ("1e-3", "0.001"),
        ] {
            assert_eq!(eval(s, true).unwrap(), r, "{s}")
        }
        for bad in ["1/0", "171!", "log(0)", "(3", "foo(1)", "2+", ""] {
            assert!(eval(bad, true).is_err(), "{bad}")
        }
    }
    #[test]
    fn finance() {
        for (s, r) in [
            ("fv(10,0,3)", "30"),
            ("pmt(120,0,12)", "10"),
            ("pv(110,10%,1)", "100"),
            ("sln(500,100,4)", "100"),
            ("rate(121,100,2)", "0.1"),
            ("fx(4,2.5)", "10"),
        ] {
            assert_eq!(eval(s, true).unwrap(), r)
        }
    }
}

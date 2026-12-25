mod bits;
mod math;
mod pad;
mod units;
use slint::{ComponentHandle, LogicalSize, ModelRc, SharedString};
use std::{cell::RefCell, rc::Rc};
slint::include_modules!();
fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    Rc::new(slint::VecModel::from(rows)).into()
}

#[derive(Default)]
struct State {
    mode: usize,
    inverse: bool,
    radians: bool,
    base: usize,
    width: usize,
    group: usize,
    from: usize,
    to: usize,
    text: String,
    undo: Vec<String>,
    redo: Vec<String>,
    history: Vec<Record>,
    popup: String,
    result: bool,
    hint: String,
}
impl State {
    fn radix(&self) -> u32 {
        bits::BASES[self.base]
    }
    fn size(&self) -> u32 {
        64 >> self.width
    }
    fn word(&self) -> Option<u64> {
        bits::eval(&self.text, self.radix(), self.size())
    }
    fn choices(&self) -> Vec<&'static str> {
        match self.popup.as_str() {
            "modes" => pad::MODES.to_vec(),
            "menu" => vec!["Toggle dark mode", "Clear history", "About", "Close"],
            "group" => units::GROUPS.iter().map(|g| g.0).collect(),
            "from" | "to" => units::GROUPS[self.group].1.iter().map(|u| u.0).collect(),
            "base" => vec!["Decimal", "Hexadecimal", "Binary", "Octal"],
            "width" => vec!["64-bit", "32-bit", "16-bit", "8-bit"],
            "x ▾" => vec!["π", "e", "i", "Last answer"],
            "f(x) ▾" => vec![
                "sin", "cos", "tan", "ln", "log", "abs", "floor", "ceil", "exp", "x!", "xʸ",
            ],
            _ => vec![],
        }
    }
    fn replace(&mut self, s: String) {
        if self.text != s {
            if self.undo.len() >= 128 {
                self.undo.remove(0);
            }
            self.undo.push(std::mem::replace(&mut self.text, s));
            self.redo.clear();
        }
        self.result = false;
        self.hint.clear();
    }
    fn refresh(&self, w: &Calculator) {
        w.set_undoable(!self.undo.is_empty());
        w.set_redoable(!self.redo.is_empty());
        w.set_result(self.result);
        let guide = if self.mode == 2 && self.hint.is_empty() {
            pad::guidance(&self.text)
        } else {
            None
        };
        w.set_message(guide.as_deref().unwrap_or(&self.hint).into());
        if self.mode == 5 {
            let (name, u) = units::GROUPS[self.group];
            w.set_category(name.into());
            w.set_source(u[self.from].0.into());
            w.set_destination(u[self.to].0.into());
            w.set_output(units::convert(&self.text, self.group, self.from, self.to).into());
        } else if self.mode == 3 {
            if let Some(v) = self.word() {
                let digits = format!("{v:064b}");
                let lines = digits
                    .as_bytes()
                    .chunks(32)
                    .map(|row| {
                        row.chunks(4)
                            .map(|x| std::str::from_utf8(x).unwrap())
                            .collect::<Vec<_>>()
                            .join("  ")
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                w.set_output(lines.into());
                w.set_message(format!("DEC {v}     OCT {v:o}     HEX {v:X}").into());
            } else {
                w.set_output("".into())
            }
        }
    }
    fn sync(&self, w: &Calculator) {
        w.set_mode(self.mode as i32);
        w.set_mode_name(pad::MODES[self.mode].into());
        w.set_formula(self.text.as_str().into());
        w.set_keys(model(pad::layout(
            self.mode,
            self.inverse,
            !self.radians,
            self.base,
            self.width,
        )));
        w.set_choices(model(
            self.choices()
                .into_iter()
                .map(SharedString::from)
                .collect::<Vec<_>>(),
        ));
        self.refresh(w);
        w.invoke_position(self.text.len() as i32);
    }
    fn choose(&mut self, w: &Calculator, i: usize) {
        let Some(&item) = self.choices().get(i) else {
            return;
        };
        match std::mem::take(&mut self.popup).as_str() {
            "modes" => {
                if self.mode == 3 && i == 3 {
                    self.sync(w);
                    return;
                }
                if self.mode == 3
                    && let Some(n) = self.word()
                {
                    self.replace(n.to_string())
                }
                self.mode = i;
                self.base = 0;
                self.inverse = false;
                self.hint.clear();
                if !w.window().is_maximized() {
                    let h = w
                        .window()
                        .size()
                        .to_logical(w.window().scale_factor())
                        .height;
                    w.window().set_size(LogicalSize::new(
                        if (1..=4).contains(&i) { 700. } else { 360. },
                        h,
                    ));
                }
            }
            "group" => {
                self.group = i;
                self.from = 0;
                self.to = 1
            }
            "from" => self.from = i,
            "to" => self.to = i,
            "base" | "width" => {
                let n = self.word();
                if n.is_none() && !self.text.is_empty() {
                    self.hint = "Finish the integer expression first".into()
                } else {
                    if item.ends_with("bit") {
                        self.width = i
                    } else {
                        self.base = i
                    }
                    if let Some(v) = n {
                        self.replace(bits::show(
                            v & (u64::MAX >> (64 - self.size())),
                            self.radix(),
                        ));
                    }
                }
            }
            "menu" => match i {
                0 => w.set_night(!w.get_night()),
                1 => {
                    self.history.clear();
                    w.set_history(ModelRc::default());
                }
                2 => w.set_about(true),
                _ => {
                    let _ = w.hide();
                }
            },
            _ => {
                self.command(w, item);
                return;
            }
        }
        self.sync(w)
    }
    fn calculate(&mut self, w: &Calculator) {
        if self.text.is_empty() || self.mode == 5 {
            return;
        }
        let value = if self.mode == 3 {
            self.word()
                .map(|n| bits::show(n, self.radix()))
                .ok_or("Invalid integer or operation")
        } else {
            math::eval(&self.text, !self.radians)
        };
        match value {
            Ok(answer) => {
                self.history.push(Record {
                    expression: self.text.replace('*', "×").replace('/', "÷").into(),
                    answer: answer.as_str().into(),
                });
                if self.history.len() > 200 {
                    self.history.remove(0);
                }
                w.set_history(model(self.history.clone()));
                self.replace(answer);
                self.result = true;
                let weak = w.as_weak();
                slint::Timer::single_shot(std::time::Duration::from_millis(20), move || {
                    if let Some(w) = weak.upgrade() {
                        w.invoke_bottom()
                    }
                });
            }
            Err(msg) => self.hint = msg.into(),
        }
    }
    fn command(&mut self, w: &Calculator, key: &str) {
        self.popup.clear();
        match key {
            "undo" => {
                if let Some(s) = self.undo.pop() {
                    self.redo.push(std::mem::replace(&mut self.text, s));
                    self.result = false;
                    self.hint.clear()
                }
            }
            "redo" => {
                if let Some(s) = self.redo.pop() {
                    self.undo.push(std::mem::replace(&mut self.text, s));
                    self.result = false;
                    self.hint.clear()
                }
            }
            "modes" | "menu" | "group" | "from" | "to" | "x ▾" | "f(x) ▾" => {
                self.popup = key.into()
            }
            "dismiss" => {}
            "=" => self.calculate(w),
            "⇅" => std::mem::swap(&mut self.from, &mut self.to),
            "Deg" | "Rad" => self.radians = !self.radians,
            "⇧⁻¹" | "⇧" => self.inverse = !self.inverse,
            "⌫" => {
                let mut s = self.text.clone();
                s.pop();
                self.replace(s)
            }
            "±" => self.replace(if self.text.starts_with('-') {
                self.text[1..].to_string()
            } else {
                format!("-{}", self.text)
            }),
            "ROL" | "ROR" | "Ones" | "Zeros" | "Reverse bits" => {
                if let Some(n) = self.word() {
                    let width = self.size();
                    let value = match key {
                        "ROL" => (n << 1) | (n >> (width - 1)),
                        "ROR" => (n >> 1) | (n << (width - 1)),
                        "Ones" => n.count_ones() as u64,
                        "Zeros" => (width - n.count_ones()) as u64,
                        _ => n.reverse_bits() >> (64 - width),
                    };
                    self.replace(bits::show(value & (u64::MAX >> (64 - width)), self.radix()));
                    self.result = true;
                } else {
                    self.hint = "Enter an integer first".into()
                }
            }
            "AC" => self.replace(String::new()),
            "C" if self.mode != 3 => self.replace(String::new()),
            "Ans" | "Last answer" => {
                if let Some(v) = self.history.last() {
                    self.replace(v.answer.to_string())
                }
            }
            _ if key.ends_with("bit ▾") => self.popup = "width".into(),
            _ if key.ends_with('▾') => self.popup = "base".into(),
            _ => {
                let token = match key {
                    "NOR" => "↓".into(),
                    "x²" => "^2".into(),
                    "xʸ" => "^".into(),
                    "x⁻¹" => "^(-1)".into(),
                    "√" => "sqrt(".into(),
                    "x!" => "!".into(),
                    "|x|" => "abs(".into(),
                    "logᵧ" => "log(".into(),
                    "Currency conversion" => "fx(".into(),

                    "( )" => {
                        if self.text.matches('(').count() > self.text.matches(')').count()
                            && !self.text.ends_with(['(', '+', '−', '÷', '×', ','])
                        {
                            ")".into()
                        } else {
                            "(".into()
                        }
                    }
                    "mod" => " mod ".into(),
                    _ if key.len() > 1
                        && key.chars().all(char::is_alphabetic)
                        && !matches!(key, "π" | "⊕") =>
                    {
                        format!("{}(", key.to_lowercase())
                    }
                    _ => key.to_string(),
                };
                let mut s = self.text.clone();
                if self.result
                    && (token.ends_with('(')
                        || token.starts_with(|c: char| c.is_ascii_digit())
                        || matches!(key, "." | "π" | "e" | "i"))
                {
                    s.clear()
                }
                if self.result && token.starts_with('^') && (s.starts_with('-') || s.contains('×'))
                {
                    s = format!("({s})");
                }
                s.push_str(&token);
                self.replace(s);
            }
        }
        self.sync(w);
    }
}
fn main() -> Result<(), slint::PlatformError> {
    let w = Calculator::new()?;
    let left = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.wm.preferences", "button-layout"])
        .output()
        .ok()
        .is_some_and(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split(':')
                .next()
                .unwrap_or("")
                .contains("close")
        });
    w.set_left(left);
    let state = Rc::new(RefCell::new(State {
        to: 1,
        ..Default::default()
    }));
    state.borrow().sync(&w);
    let weak = w.as_weak();
    let s = state.clone();
    w.on_command(move |k| {
        if let Some(w) = weak.upgrade() {
            s.borrow_mut().command(&w, k.as_str())
        }
    });
    let weak = w.as_weak();
    let s = state.clone();
    w.on_select_item(move |i| {
        if let Some(w) = weak.upgrade() {
            s.borrow_mut().choose(&w, i as usize)
        }
    });
    let weak = w.as_weak();
    let s = state.clone();
    w.on_edit(move |v| {
        if let Some(w) = weak.upgrade() {
            let mut s = s.borrow_mut();
            s.replace(v.to_string());
            s.refresh(&w)
        }
    });
    let weak = w.as_weak();
    w.on_recall(move |i| {
        if let Some(w) = weak.upgrade() {
            let mut s = state.borrow_mut();
            let answer = s.history[i as usize].answer.to_string();
            s.replace(answer);
            s.sync(&w)
        }
    });
    w.run()
}

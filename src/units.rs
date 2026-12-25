use crate::math::number;
type Units = &'static [(&'static str, f64, f64)];
pub const GROUPS: &[(&str, Units)] = &[
    (
        "Angle",
        &[
            ("Degrees (Decimal)", std::f64::consts::PI / 180., 0.),
            ("Radians", 1., 0.),
            ("Turns", std::f64::consts::TAU, 0.),
        ],
    ),
    (
        "Length",
        &[
            ("Metres", 1., 0.),
            ("Feet", 0.3048, 0.),
            ("Kilometres", 1000., 0.),
            ("Miles", 1609.344, 0.),
            ("Inches", 0.0254, 0.),
            ("Centimetres", 0.01, 0.),
        ],
    ),
    (
        "Mass",
        &[
            ("Kilograms", 1., 0.),
            ("Pounds", 0.45359237, 0.),
            ("Grams", 0.001, 0.),
            ("Ounces", 0.028349523125, 0.),
        ],
    ),
    (
        "Temperature",
        &[
            ("Celsius", 1., 0.),
            ("Fahrenheit", 5. / 9., -32.),
            ("Kelvin", 1., -273.15),
        ],
    ),
    (
        "Time",
        &[
            ("Hours", 3600., 0.),
            ("Minutes", 60., 0.),
            ("Seconds", 1., 0.),
            ("Days", 86400., 0.),
        ],
    ),
    (
        "Volume",
        &[
            ("Litres", 1., 0.),
            ("US gallons", 3.785411784, 0.),
            ("Millilitres", 0.001, 0.),
            ("Cubic metres", 1000., 0.),
        ],
    ),
    (
        "Data",
        &[
            ("Bytes", 1., 0.),
            ("Bits", 0.125, 0.),
            ("KiB", 1024., 0.),
            ("MiB", 1048576., 0.),
            ("MB", 1e6, 0.),
        ],
    ),
];
pub fn convert(input: &str, g: usize, a: usize, b: usize) -> String {
    let u = GROUPS[g].1;
    let Ok(n) = input.parse::<f64>() else {
        return "—".into();
    };
    let r = (n + u[a].2) * u[a].1 / u[b].1 - u[b].2;
    if r.is_finite() {
        number(r)
    } else {
        "—".into()
    }
}
#[test]
fn conversions() {
    assert_eq!(convert("18", 0, 0, 1), "0.31415926535898");
    assert_eq!(convert("32", 3, 1, 0), "0");
    assert_eq!(convert("100", 3, 0, 1), "212");
    assert_eq!(convert("1", 6, 3, 2), "1024");
}

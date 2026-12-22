use std::collections::HashMap;
use std::f64::consts::{E, PI};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AngleUnit {
    Deg,
    Rad,
    Grad,
}

impl AngleUnit {
    #[allow(dead_code)]
    pub fn short(self) -> &'static str {
        match self {
            AngleUnit::Deg => "D",
            AngleUnit::Rad => "R",
            AngleUnit::Grad => "G",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            AngleUnit::Deg => "DEG",
            AngleUnit::Rad => "RAD",
            AngleUnit::Grad => "GRAD",
        }
    }
    #[allow(dead_code)]
    pub fn next(self) -> Self {
        match self {
            AngleUnit::Deg => AngleUnit::Rad,
            AngleUnit::Rad => AngleUnit::Grad,
            AngleUnit::Grad => AngleUnit::Deg,
        }
    }
    pub fn to_rad(self, v: f64) -> f64 {
        match self {
            AngleUnit::Deg => v * PI / 180.0,
            AngleUnit::Rad => v,
            AngleUnit::Grad => v * PI / 200.0,
        }
    }
    pub fn from_rad(self, v: f64) -> f64 {
        match self {
            AngleUnit::Deg => v * 180.0 / PI,
            AngleUnit::Rad => v,
            AngleUnit::Grad => v * 200.0 / PI,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

pub fn clean_zero(x: f64) -> f64 {
    if !x.is_finite() {
        x
    } else if x.abs() < 1e-12 {
        0.0
    } else {
        x
    }
}

impl Complex {
    pub fn new(re: f64, im: f64) -> Self {
        Self {
            re: clean_zero(re),
            im: clean_zero(im),
        }
    }
    pub fn real(re: f64) -> Self {
        Self::new(re, 0.0)
    }
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }
    pub fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
    pub fn mul(self, o: Self) -> Self {
        Self::new(
            self.re * o.re - self.im * o.im,
            self.re * o.im + self.im * o.re,
        )
    }
    pub fn div(self, o: Self) -> Result<Self, String> {
        let d = o.re * o.re + o.im * o.im;
        if d == 0.0 {
            return Err("Math ERROR".into());
        }
        Ok(Self::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        ))
    }
    pub fn exp(self) -> Self {
        let r = self.re.exp();
        Self::new(r * self.im.cos(), r * self.im.sin())
    }
    pub fn ln(self) -> Result<Self, String> {
        let r = self.abs();
        if r == 0.0 {
            return Err("Math ERROR".into());
        }
        Ok(Self::new(r.ln(), self.arg()))
    }
    pub fn sqrt(self) -> Self {
        if self.im == 0.0 && self.re >= 0.0 {
            return Self::real(self.re.sqrt());
        }
        let r = self.abs();
        let re = ((r + self.re) / 2.0).sqrt();
        let im = (if self.im < 0.0 { -1.0 } else { 1.0 }) * ((r - self.re).max(0.0) / 2.0).sqrt();
        Self::new(re, im)
    }
    pub fn pow(self, b: Self) -> Result<Self, String> {
        if self.im == 0.0 && b.im == 0.0 {
            if self.re == 0.0 {
                return if b.re > 0.0 {
                    Ok(Self::real(0.0))
                } else if b.re == 0.0 {
                    Ok(Self::real(1.0))
                } else {
                    Err("Math ERROR".into())
                };
            }
            if self.re > 0.0 {
                return Ok(Self::real(self.re.powf(b.re)));
            }
            if (b.re - b.re.round()).abs() < 1e-12 {
                return Ok(Self::real(self.re.powf(b.re.round())));
            }
            if let Some((p, q)) = approx_rational(b.re, 1000, 1e-10) {
                if q % 2 != 0 {
                    let mag = self.re.abs().powf(b.re);
                    return Ok(Self::real(if p % 2 == 0 { mag } else { -mag }));
                }
            }
        }
        if self.re == 0.0 && self.im == 0.0 {
            return if b.re > 0.0 && b.im == 0.0 {
                Ok(Self::real(0.0))
            } else {
                Err("Math ERROR".into())
            };
        }
        Ok(b.mul(self.ln()?).exp())
    }
}

#[derive(Debug, Clone)]
pub struct EvalEnv {
    pub angle_unit: AngleUnit,
    pub complex_mode: bool,
    pub vars: HashMap<String, Complex>,
}

impl Default for EvalEnv {
    fn default() -> Self {
        let mut vars = HashMap::new();
        for name in ["A", "B", "C", "D", "E", "F", "X", "Y", "Z", "M", "Ans", "PreAns"] {
            vars.insert(name.to_string(), Complex::real(0.0));
        }
        Self {
            angle_unit: AngleUnit::Deg,
            complex_mode: false,
            vars,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExactRepr {
    Int(i64),
    Frac(i64, i64),
    PiFrac(i64, i64),
    Radical {
        sign: i8,
        coeff: i64,
        inside: i64,
        den: i64,
    },
}

impl ExactRepr {
    pub fn display_text(&self) -> String {
        match *self {
            ExactRepr::Int(n) => format_minus(&n.to_string()),
            ExactRepr::Frac(p, q) => {
                let s = if p < 0 { "−" } else { "" };
                format!("{}{}/{}", s, p.abs(), q)
            }
            ExactRepr::PiFrac(p, q) => {
                let s = if p < 0 { "−" } else { "" };
                let ap = p.abs();
                let num = if ap == 1 {
                    "π".to_string()
                } else {
                    format!("{}π", ap)
                };
                if q == 1 {
                    format!("{}{}", s, num)
                } else {
                    format!("{}{}/{}", s, num, q)
                }
            }
            ExactRepr::Radical {
                sign,
                coeff,
                inside,
                den,
            } => {
                let s = if sign < 0 { "−" } else { "" };
                let num = if coeff == 1 {
                    format!("√{}", inside)
                } else {
                    format!("{}√{}", coeff, inside)
                };
                if den == 1 {
                    format!("{}{}", s, num)
                } else {
                    format!("{}{}/{}", s, num, den)
                }
            }
        }
    }

    pub fn mixed_text(&self) -> Option<String> {
        if let ExactRepr::Frac(p, q) = *self {
            let ap = p.abs();
            let whole = ap / q;
            let rem = ap % q;
            if whole > 0 && rem > 0 {
                let s = if p < 0 { "−" } else { "" };
                return Some(format!("{}{} {}/{}", s, whole, rem, q));
            }
        }
        None
    }
}

#[derive(Debug, Clone)]
pub enum EvalResult {
    Real {
        value: f64,
        exact: Option<ExactRepr>,
    },
    Complex(Complex),
    DivRem {
        q: i64,
        r: i64,
    },
}

pub fn format_minus(s: &str) -> String {
    s.replace('-', "−")
}

pub fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

pub fn lcm_i64(a: i64, b: i64) -> i64 {
    let a = a.abs();
    let b = b.abs();
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd_i64(a, b)).saturating_mul(b)
    }
}

pub fn factorial(n: f64) -> Result<f64, String> {
    if !n.is_finite() || n < 0.0 || (n - n.round()).abs() > 1e-10 {
        return Err("Math ERROR".into());
    }
    let k = n.round() as u64;
    if k > 170 {
        return Err("Math ERROR".into());
    }
    let mut res = 1.0_f64;
    for i in 2..=k {
        res *= i as f64;
    }
    Ok(res)
}

pub fn npr(n: f64, r: f64) -> Result<f64, String> {
    if n < 0.0 || r < 0.0 || r > n || (n - n.round()).abs() > 1e-10 || (r - r.round()).abs() > 1e-10
    {
        return Err("Math ERROR".into());
    }
    let (ni, ri) = (n.round() as u64, r.round() as u64);
    let mut res = 1.0_f64;
    for i in 0..ri {
        res *= (ni - i) as f64;
        if !res.is_finite() {
            return Err("Math ERROR".into());
        }
    }
    Ok(res)
}

pub fn ncr(n: f64, r: f64) -> Result<f64, String> {
    if n < 0.0 || r < 0.0 || r > n || (n - n.round()).abs() > 1e-10 || (r - r.round()).abs() > 1e-10
    {
        return Err("Math ERROR".into());
    }
    let ni = n.round() as u64;
    let mut ri = r.round() as u64;
    ri = ri.min(ni - ri);
    let mut res = 1.0_f64;
    for i in 1..=ri {
        res = (res * (ni - ri + i) as f64) / (i as f64);
    }
    Ok(res.round())
}

fn to_superscript_digits(n: u32) -> String {
    n.to_string()
        .chars()
        .map(|c| match c {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            _ => c,
        })
        .collect()
}

pub fn prime_factorize(val: f64) -> Option<String> {
    if !val.is_finite() || (val - val.round()).abs() > 1e-10 || val.abs() > 1e12 {
        return None;
    }
    let raw = val.round() as i64;
    if raw.abs() <= 1 {
        return Some(format_minus(&raw.to_string()));
    }
    let sign = if raw < 0 { "−" } else { "" };
    let mut n = raw.abs();
    let mut parts = Vec::new();
    let mut d = 2_i64;
    while d * d <= n {
        let mut cnt = 0_u32;
        while n % d == 0 {
            n /= d;
            cnt += 1;
        }
        if cnt > 0 {
            if cnt == 1 {
                parts.push(d.to_string());
            } else {
                parts.push(format!("{}{}", d, to_superscript_digits(cnt)));
            }
        }
        d = if d == 2 { 3 } else { d + 2 };
    }
    if n > 1 {
        parts.push(n.to_string());
    }
    Some(format!("{}{}", sign, parts.join("×")))
}

pub fn to_dms(val: f64) -> Option<String> {
    if !val.is_finite() {
        return None;
    }
    let sign = if val < 0.0 { "−" } else { "" };
    let abs = val.abs();
    let mut d = (abs + 1e-12).floor() as i64;
    let rem = (abs - d as f64) * 60.0;
    let mut m = (rem + 1e-10).floor() as i64;
    let mut s = (rem - m as f64) * 60.0;
    if (s - 60.0).abs() < 1e-4 {
        s = 0.0;
        m += 1;
    }
    if m >= 60 {
        m -= 60;
        d += 1;
    }
    let sr = (s * 100.0).round() / 100.0;
    let sr_str = if (sr - sr.round()).abs() < 1e-9 {
        format!("{}", sr.round() as i64)
    } else {
        format!("{}", sr)
    };
    Some(format!("{}{}°{}′{}″", sign, d, m, sr_str))
}

pub fn approx_rational(x: f64, max_den: i64, tol: f64) -> Option<(i64, i64)> {
    if !x.is_finite() {
        return None;
    }
    let sign = if x < 0.0 { -1_i64 } else { 1_i64 };
    let ax = x.abs();
    if ax == 0.0 {
        return Some((0, 1));
    }
    if ax > 1e9 {
        return None;
    }
    let (mut h1, mut h2, mut k1, mut k2) = (1_i64, 0_i64, 0_i64, 1_i64);
    let mut b = ax;
    for _ in 0..32 {
        let a = b.floor() as i64;
        let h = a.saturating_mul(h1).saturating_add(h2);
        let k = a.saturating_mul(k1).saturating_add(k2);
        if k > max_den || k <= 0 {
            break;
        }
        h2 = h1;
        h1 = h;
        k2 = k1;
        k1 = k;
        if (ax - (h1 as f64) / (k1 as f64)).abs() <= tol * ax.max(1.0) {
            let g = gcd_i64(h1, k1);
            return Some((sign * (h1 / g), k1 / g));
        }
        let frac = b - (a as f64);
        if frac < 1e-13 {
            break;
        }
        b = 1.0 / frac;
    }
    if k1 > 0 && (ax - (h1 as f64) / (k1 as f64)).abs() <= tol * ax.max(1.0) {
        let g = gcd_i64(h1, k1);
        return Some((sign * (h1 / g), k1 / g));
    }
    None
}

fn extract_square_factor(n: i64) -> (i64, i64) {
    let mut out = 1_i64;
    let mut inside = n;
    let mut d = 2_i64;
    while d * d <= inside {
        while inside % (d * d) == 0 {
            out *= d;
            inside /= d * d;
        }
        d += 1;
    }
    (out, inside)
}

pub fn recognize_exact(val: f64) -> Option<ExactRepr> {
    if !val.is_finite() {
        return None;
    }
    if val.abs() < 1e-12 {
        return Some(ExactRepr::Int(0));
    }
    if let Some((p, q)) = approx_rational(val, 10000, 1e-10) {
        return Some(if q == 1 {
            ExactRepr::Int(p)
        } else {
            ExactRepr::Frac(p, q)
        });
    }
    if let Some((p, q)) = approx_rational(val / PI, 1000, 1e-10) {
        if p != 0 {
            return Some(ExactRepr::PiFrac(p, q));
        }
    }
    let sq = val * val;
    if sq > 1e-9 && sq < 1e9 {
        if let Some((p, q)) = approx_rational(sq, 2000, 1e-9) {
            if p > 0 {
                if let Some(prod) = p.checked_mul(q) {
                    if prod <= 2_000_000 {
                        let (out, inside) = extract_square_factor(prod);
                        if inside > 1 && inside <= 500 {
                            let g = gcd_i64(out, q);
                            return Some(ExactRepr::Radical {
                                sign: if val < 0.0 { -1 } else { 1 },
                                coeff: out / g,
                                inside,
                                den: q / g,
                            });
                        }
                    }
                }
            }
        }
    }
    None
}

pub fn format_decimal(val: f64, digits: usize) -> String {
    if !val.is_finite() {
        return if val.is_nan() {
            "Math ERROR".into()
        } else if val > 0.0 {
            "∞".into()
        } else {
            "−∞".into()
        };
    }
    let v = clean_zero(val);
    if v == 0.0 {
        return "0".into();
    }
    let sign = if v < 0.0 { "−" } else { "" };
    let abs = v.abs();
    if abs >= 1e10 || abs < 1e-4 {
        let exp = abs.log10().floor() as i32;
        let mant = abs / 10_f64.powi(exp);
        let prec = digits.saturating_sub(2).min(8);
        let m_str = trim_trailing_zeros(&format!("{:.*}", prec, mant));
        let exp_str = format_minus(&exp.to_string());
        return format!("{}{}×10^{}", sign, m_str, exp_str);
    }
    let int_digits = if abs >= 1.0 {
        abs.log10().floor() as usize + 1
    } else {
        0
    };
    let dec_places = digits.saturating_sub(int_digits).min(10);
    let raw = format!("{:.*}", dec_places, abs);
    format!("{}{}", sign, trim_trailing_zeros(&raw))
}

fn trim_trailing_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_string();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() {
        "0".into()
    } else {
        trimmed.to_string()
    }
}

pub fn format_exact_or_dec(val: f64, digits: usize) -> String {
    if let Some(ex) = recognize_exact(val) {
        ex.display_text()
    } else {
        format_decimal(val, digits)
    }
}

pub fn format_complex(c: Complex, prefer_exact: bool, polar: bool, unit: AngleUnit) -> String {
    if polar {
        let r = c.abs();
        let ang = unit.from_rad(c.arg());
        let rs = if prefer_exact {
            format_exact_or_dec(r, 8)
        } else {
            format_decimal(r, 8)
        };
        let as_ = if prefer_exact {
            format_exact_or_dec(ang, 7)
        } else {
            format_decimal(ang, 7)
        };
        return format!("{}∠{}", rs, as_);
    }
    let re = clean_zero(c.re);
    let im = clean_zero(c.im);
    if im == 0.0 {
        return if prefer_exact {
            format_exact_or_dec(re, 10)
        } else {
            format_decimal(re, 10)
        };
    }
    let im_mag_str = if (im.abs() - 1.0).abs() < 1e-12 {
        String::new()
    } else if prefer_exact {
        format_exact_or_dec(im.abs(), 8)
    } else {
        format_decimal(im.abs(), 8)
    };
    if re == 0.0 {
        return format!("{}{}i", if im < 0.0 { "−" } else { "" }, im_mag_str);
    }
    let re_str = if prefer_exact {
        format_exact_or_dec(re, 8)
    } else {
        format_decimal(re, 8)
    };
    let op = if im < 0.0 { " − " } else { " + " };
    format!("{}{}{}i", re_str, op, im_mag_str)
}

// ---------- Tokenizer & Recursive Descent Parser ----------
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(String),
    LParen,
    RParen,
    Comma,
    Postfix(String),
}

fn tokenize(input: &str) -> Result<Vec<Tok>, String> {
    let normalized = input
        .replace('×', "*")
        .replace("÷R", " divr ")
        .replace('÷', "/")
        .replace('−', "-")
        .replace('–', "-")
        .replace("²", "^2")
        .replace("³", "^3")
        .replace("⁻¹", "^(-1)")
        .replace("√", "sqrt")
        .replace("sin⁻¹", "asin")
        .replace("cos⁻¹", "acos")
        .replace("tan⁻¹", "atan");

    let chars: Vec<char> = normalized.chars().collect();
    let mut raw = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() {
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() || ch == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let v = s.parse::<f64>().map_err(|_| "Syntax ERROR".to_string())?;
            raw.push(Tok::Num(v));
            continue;
        }
        if ch.is_alphabetic() || ch == 'π' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == 'π') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            if word.eq_ignore_ascii_case("divr") {
                raw.push(Tok::Op("divr".into()));
            } else if word == "nPr" {
                raw.push(Tok::Op("nPr".into()));
            } else if word == "nCr" {
                raw.push(Tok::Op("nCr".into()));
            } else if is_known_token(&word) {
                raw.push(Tok::Ident(word));
            } else {
                // Split implicit multi-letter product like "xy" or "2x" -> x, y
                for c in word.chars() {
                    raw.push(Tok::Ident(c.to_string()));
                }
            }
            continue;
        }
        match ch {
            '+' | '-' | '*' | '/' | '^' | '=' | '∠' => {
                raw.push(Tok::Op(ch.to_string()));
                i += 1;
            }
            '(' => {
                raw.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                raw.push(Tok::RParen);
                i += 1;
            }
            ',' => {
                raw.push(Tok::Comma);
                i += 1;
            }
            '!' | '%' | '°' => {
                raw.push(Tok::Postfix(ch.to_string()));
                i += 1;
            }
            _ => return Err(format!("Syntax ERROR ('{}')", ch)),
        }
    }

    // Insert implicit multiplication
    let mut out = Vec::with_capacity(raw.len() + 8);
    for tok in raw {
        if let Some(prev) = out.last() {
            if ends_val(prev) && starts_val(&tok) {
                // Don't insert '*' between function name and '('
                let is_fn_call = matches!(prev, Tok::Ident(name) if is_func_name(name))
                    && matches!(tok, Tok::LParen);
                if !is_fn_call {
                    out.push(Tok::Op("*".into()));
                }
            }
        }
        out.push(tok);
    }
    Ok(out)
}

fn is_func_name(s: &str) -> bool {
    matches!(
        s.to_ascii_lowercase().as_str(),
        "sin"
            | "cos"
            | "tan"
            | "asin"
            | "acos"
            | "atan"
            | "sinh"
            | "cosh"
            | "tanh"
            | "ln"
            | "log"
            | "logb"
            | "sqrt"
            | "cbrt"
            | "nroot"
            | "abs"
            | "gcd"
            | "lcm"
            | "npr"
            | "ncr"
            | "pol"
            | "rec"
            | "int"
            | "intg"
            | "arg"
            | "conjg"
            | "rep"
            | "imp"
            | "deriv"
            | "integ"
            | "sum"
    )
}

fn is_known_token(s: &str) -> bool {
    is_func_name(s)
        || matches!(
            s,
            "pi" | "π" | "e" | "i" | "Ans" | "PreAns" | "A" | "B" | "C" | "D" | "E" | "F" | "X" | "Y" | "Z" | "M" | "x" | "y" | "z"
        )
}

fn ends_val(t: &Tok) -> bool {
    matches!(t, Tok::Num(_) | Tok::RParen | Tok::Postfix(_))
        || matches!(t, Tok::Ident(s) if !is_func_name(s))
}

fn starts_val(t: &Tok) -> bool {
    matches!(t, Tok::Num(_) | Tok::LParen | Tok::Ident(_))
}

// Parse top-level comma-separated argument slices for special calculus functions
fn find_top_level_op(tokens: &[Tok], op: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (idx, t) in tokens.iter().enumerate() {
        match t {
            Tok::LParen => depth += 1,
            Tok::RParen => depth = depth.saturating_sub(1),
            Tok::Op(s) if depth == 0 && s == op => return Some(idx),
            _ => {}
        }
    }
    None
}

pub fn evaluate_expression(expr: &str, env: &EvalEnv) -> Result<EvalResult, String> {
    let tokens = tokenize(expr)?;
    if tokens.is_empty() {
        return Err("Syntax ERROR".into());
    }
    if let Some(idx) = find_top_level_op(&tokens, "divr") {
        let l = eval_real_tokens(&tokens[..idx], env)?;
        let r = eval_real_tokens(&tokens[idx + 1..], env)?;
        if (l - l.round()).abs() > 1e-10 || (r - r.round()).abs() > 1e-10 || r.round() == 0.0 {
            return Err("Math ERROR".into());
        }
        let (li, ri) = (l.round() as i64, r.round() as i64);
        return Ok(EvalResult::DivRem {
            q: li / ri,
            r: li % ri,
        });
    }

    let c = eval_complex_tokens(&tokens, env)?;
    if c.im.abs() < 1e-11 {
        let re = clean_zero(c.re);
        if !re.is_finite() {
            return Err("Math ERROR".into());
        }
        Ok(EvalResult::Real {
            value: re,
            exact: recognize_exact(re),
        })
    } else if env.complex_mode {
        Ok(EvalResult::Complex(c))
    } else {
        Err("Math ERROR".into())
    }
}

#[allow(dead_code)]
pub fn eval_real_expression(expr: &str, env: &EvalEnv) -> Result<f64, String> {
    let tokens = tokenize(expr)?;
    eval_real_tokens(&tokens, env)
}

fn eval_real_tokens(tokens: &[Tok], env: &EvalEnv) -> Result<f64, String> {
    let c = eval_complex_tokens(tokens, env)?;
    if c.im.abs() > 1e-9 || !c.re.is_finite() {
        return Err("Math ERROR".into());
    }
    Ok(clean_zero(c.re))
}

fn eval_complex_tokens(tokens: &[Tok], env: &EvalEnv) -> Result<Complex, String> {
    if tokens.is_empty() {
        return Err("Syntax ERROR".into());
    }
    let mut p = Parser {
        tokens,
        pos: 0,
        env,
    };
    let val = p.parse_add_sub()?;
    if p.pos < p.tokens.len() {
        return Err("Syntax ERROR".into());
    }
    Ok(val)
}

struct Parser<'a> {
    tokens: &'a [Tok],
    pos: usize,
    env: &'a EvalEnv,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Tok> {
        self.tokens.get(self.pos)
    }
    fn next(&mut self) -> Option<&'a Tok> {
        let t = self.tokens.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn parse_add_sub(&mut self) -> Result<Complex, String> {
        let mut left = self.parse_mul_div()?;
        while let Some(Tok::Op(op)) = self.peek() {
            if op == "+" || op == "-" {
                let op = op.clone();
                self.next();
                let right = self.parse_mul_div()?;
                left = if op == "+" {
                    left.add(right)
                } else {
                    left.sub(right)
                };
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_mul_div(&mut self) -> Result<Complex, String> {
        let mut left = self.parse_polar()?;
        while let Some(Tok::Op(op)) = self.peek() {
            if op == "*" || op == "/" {
                let op = op.clone();
                self.next();
                let right = self.parse_polar()?;
                left = if op == "*" {
                    left.mul(right)
                } else {
                    left.div(right)?
                };
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_polar(&mut self) -> Result<Complex, String> {
        let mut left = self.parse_comb()?;
        while let Some(Tok::Op(op)) = self.peek() {
            if op == "∠" {
                self.next();
                let right = self.parse_comb()?;
                if !self.env.complex_mode {
                    return Err("Math ERROR".into());
                }
                let r = left.re;
                let th = self.env.angle_unit.to_rad(right.re);
                left = Complex::new(r * th.cos(), r * th.sin());
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_comb(&mut self) -> Result<Complex, String> {
        let mut left = self.parse_unary()?;
        while let Some(Tok::Op(op)) = self.peek() {
            if op == "nPr" || op == "nCr" {
                let op = op.clone();
                self.next();
                let right = self.parse_unary()?;
                let v = if op == "nPr" {
                    npr(left.re, right.re)?
                } else {
                    ncr(left.re, right.re)?
                };
                left = Complex::real(v);
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Complex, String> {
        if let Some(Tok::Op(op)) = self.peek() {
            if op == "+" || op == "-" {
                let is_neg = op == "-";
                self.next();
                let v = self.parse_unary()?;
                return Ok(if is_neg {
                    Complex::new(-v.re, -v.im)
                } else {
                    v
                });
            }
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<Complex, String> {
        let mut base = self.parse_postfix()?;
        if let Some(Tok::Op(op)) = self.peek() {
            if op == "^" {
                self.next();
                let exp = self.parse_unary()?;
                base = base.pow(exp)?;
            }
        }
        Ok(base)
    }

    fn parse_postfix(&mut self) -> Result<Complex, String> {
        let mut val = self.parse_primary()?;
        while let Some(Tok::Postfix(pf)) = self.peek() {
            let pf = pf.clone();
            self.next();
            match pf.as_str() {
                "!" => {
                    if val.im.abs() > 1e-10 {
                        return Err("Math ERROR".into());
                    }
                    val = Complex::real(factorial(val.re)?);
                }
                "%" => val = val.div(Complex::real(100.0))?,
                "°" => {
                    if self.env.angle_unit == AngleUnit::Rad {
                        val = Complex::real(val.re * PI / 180.0);
                    } else if self.env.angle_unit == AngleUnit::Grad {
                        val = Complex::real(val.re * 200.0 / 180.0);
                    }
                }
                _ => {}
            }
        }
        Ok(val)
    }

    fn capture_raw_arg_slices(&mut self) -> Result<Vec<&'a [Tok]>, String> {
        if !matches!(self.peek(), Some(Tok::LParen)) {
            return Err("Syntax ERROR".into());
        }
        self.next(); // consume '('
        let mut args = Vec::new();
        let mut start = self.pos;
        let mut depth = 0usize;
        while self.pos < self.tokens.len() {
            match &self.tokens[self.pos] {
                Tok::LParen => depth += 1,
                Tok::RParen => {
                    if depth == 0 {
                        if self.pos > start {
                            args.push(&self.tokens[start..self.pos]);
                        }
                        self.pos += 1; // consume ')'
                        return Ok(args);
                    }
                    depth -= 1;
                }
                Tok::Comma if depth == 0 => {
                    args.push(&self.tokens[start..self.pos]);
                    start = self.pos + 1;
                }
                _ => {}
            }
            self.pos += 1;
        }
        if self.pos > start {
            args.push(&self.tokens[start..self.pos]);
        }
        Ok(args)
    }

    fn parse_primary(&mut self) -> Result<Complex, String> {
        let tok = self.peek().ok_or_else(|| "Syntax ERROR".to_string())?;
        match tok {
            Tok::Num(v) => {
                let v = *v;
                self.next();
                Ok(Complex::real(v))
            }
            Tok::LParen => {
                self.next();
                let v = self.parse_add_sub()?;
                if matches!(self.peek(), Some(Tok::RParen)) {
                    self.next();
                }
                Ok(v)
            }
            Tok::Ident(name) => {
                let name = name.clone();
                self.next();
                let low = name.to_ascii_lowercase();

                // Special lazy calculus functions: deriv(expr, at), integ(expr, lo, hi), sum(expr, lo, hi)
                if matches!(low.as_str(), "deriv" | "integ" | "sum") {
                    let slices = self.capture_raw_arg_slices()?;
                    return self.eval_calculus(&low, &slices);
                }

                if is_func_name(&low) {
                    let mut args = Vec::new();
                    if matches!(self.peek(), Some(Tok::LParen)) {
                        self.next();
                        if !matches!(self.peek(), Some(Tok::RParen) | None) {
                            args.push(self.parse_add_sub()?);
                            while matches!(self.peek(), Some(Tok::Comma)) {
                                self.next();
                                args.push(self.parse_add_sub()?);
                            }
                        }
                        if matches!(self.peek(), Some(Tok::RParen)) {
                            self.next();
                        }
                    } else {
                        // Allow shorthand like sqrt9 or sin30
                        args.push(self.parse_unary()?);
                    }
                    return self.apply_func(&low, &args);
                }

                match name.as_str() {
                    "π" | "pi" | "PI" => Ok(Complex::real(PI)),
                    "e" => Ok(Complex::real(E)),
                    "i" => {
                        if !self.env.complex_mode {
                            Err("Math ERROR".into())
                        } else {
                            Ok(Complex::new(0.0, 1.0))
                        }
                    }
                    _ => {
                        let key = match name.as_str() {
                            "x" => "X",
                            "y" => "Y",
                            "z" => "Z",
                            other => other,
                        };
                        Ok(*self.env.vars.get(key).unwrap_or(&Complex::real(0.0)))
                    }
                }
            }
            _ => Err("Syntax ERROR".into()),
        }
    }

    fn eval_calculus(&self, kind: &str, slices: &[&[Tok]]) -> Result<Complex, String> {
        match kind {
            "deriv" => {
                if slices.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                let at = eval_real_tokens(slices[1], self.env)?;
                let eval_at = |x: f64| -> Result<f64, String> {
                    let mut sub = self.env.clone();
                    sub.complex_mode = false;
                    sub.vars.insert("X".into(), Complex::real(x));
                    eval_real_tokens(slices[0], &sub)
                };
                let h = 1e-5_f64.max(at.abs() * 1e-5);
                let d = (eval_at(at - 2.0 * h)? - 8.0 * eval_at(at - h)?
                    + 8.0 * eval_at(at + h)?
                    - eval_at(at + 2.0 * h)?)
                    / (12.0 * h);
                if !d.is_finite() {
                    return Err("Math ERROR".into());
                }
                Ok(Complex::real(clean_zero(d)))
            }
            "integ" => {
                if slices.len() < 3 {
                    return Err("Syntax ERROR".into());
                }
                let lo = eval_real_tokens(slices[1], self.env)?;
                let hi = eval_real_tokens(slices[2], self.env)?;
                let eval_at = |x: f64| -> Result<f64, String> {
                    let mut sub = self.env.clone();
                    sub.complex_mode = false;
                    sub.vars.insert("X".into(), Complex::real(x));
                    eval_real_tokens(slices[0], &sub)
                };
                let res = adaptive_simpson(&eval_at, lo, hi, 1e-9, 14)?;
                Ok(Complex::real(clean_zero(res)))
            }
            "sum" => {
                if slices.len() < 3 {
                    return Err("Syntax ERROR".into());
                }
                let lo = eval_real_tokens(slices[1], self.env)?.round() as i64;
                let hi = eval_real_tokens(slices[2], self.env)?.round() as i64;
                if hi - lo > 100_000 {
                    return Err("Math ERROR".into());
                }
                let mut acc = 0.0;
                for k in lo..=hi {
                    let mut sub = self.env.clone();
                    sub.complex_mode = false;
                    sub.vars.insert("X".into(), Complex::real(k as f64));
                    acc += eval_real_tokens(slices[0], &sub)?;
                }
                Ok(Complex::real(clean_zero(acc)))
            }
            _ => Err("Syntax ERROR".into()),
        }
    }

    fn apply_func(&self, name: &str, args: &[Complex]) -> Result<Complex, String> {
        if args.is_empty() {
            return Err("Syntax ERROR".into());
        }
        let a = args[0];
        let is_real = a.im.abs() < 1e-12;
        let r = a.re;
        match name {
            "sin" => {
                if !is_real {
                    return Err("Math ERROR".into());
                }
                Ok(Complex::real(self.env.angle_unit.to_rad(r).sin()))
            }
            "cos" => {
                if !is_real {
                    return Err("Math ERROR".into());
                }
                Ok(Complex::real(self.env.angle_unit.to_rad(r).cos()))
            }
            "tan" => {
                if !is_real {
                    return Err("Math ERROR".into());
                }
                let rad = self.env.angle_unit.to_rad(r);
                if rad.cos().abs() < 1e-13 {
                    return Err("Math ERROR".into());
                }
                Ok(Complex::real(rad.tan()))
            }
            "asin" => {
                if !is_real || !(-1.0..=1.0).contains(&r) {
                    return Err("Math ERROR".into());
                }
                Ok(Complex::real(self.env.angle_unit.from_rad(r.asin())))
            }
            "acos" => {
                if !is_real || !(-1.0..=1.0).contains(&r) {
                    return Err("Math ERROR".into());
                }
                Ok(Complex::real(self.env.angle_unit.from_rad(r.acos())))
            }
            "atan" => {
                if !is_real {
                    return Err("Math ERROR".into());
                }
                Ok(Complex::real(self.env.angle_unit.from_rad(r.atan())))
            }
            "sinh" => Ok(Complex::real(r.sinh())),
            "cosh" => Ok(Complex::real(r.cosh())),
            "tanh" => Ok(Complex::real(r.tanh())),
            "ln" => a.ln(),
            "log" => a.ln()?.div(Complex::real(10.0_f64.ln())),
            "logb" => {
                if args.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                let base = args[0].re;
                if base <= 0.0 || (base - 1.0).abs() < 1e-12 {
                    return Err("Math ERROR".into());
                }
                args[1].ln()?.div(Complex::real(base.ln()))
            }
            "sqrt" => Ok(a.sqrt()),
            "cbrt" => Ok(if is_real {
                Complex::real(r.cbrt())
            } else {
                a.pow(Complex::real(1.0 / 3.0))?
            }),
            "nroot" => {
                if args.len() < 2 || args[0].re == 0.0 {
                    return Err("Math ERROR".into());
                }
                args[1].pow(Complex::real(1.0 / args[0].re))
            }
            "abs" => Ok(Complex::real(a.abs())),
            "arg" => Ok(Complex::real(self.env.angle_unit.from_rad(a.arg()))),
            "conjg" => Ok(a.conj()),
            "rep" => Ok(Complex::real(a.re)),
            "imp" => Ok(Complex::real(a.im)),
            "int" => Ok(Complex::real(r.trunc())),
            "intg" => Ok(Complex::real(r.floor())),
            "gcd" => {
                if args.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                Ok(Complex::real(
                    gcd_i64(args[0].re.round() as i64, args[1].re.round() as i64) as f64,
                ))
            }
            "lcm" => {
                if args.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                Ok(Complex::real(
                    lcm_i64(args[0].re.round() as i64, args[1].re.round() as i64) as f64,
                ))
            }
            "npr" => {
                if args.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                Ok(Complex::real(npr(args[0].re, args[1].re)?))
            }
            "ncr" => {
                if args.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                Ok(Complex::real(ncr(args[0].re, args[1].re)?))
            }
            "pol" => {
                if args.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                Ok(Complex::real(args[0].re.hypot(args[1].re)))
            }
            "rec" => {
                if args.len() < 2 {
                    return Err("Syntax ERROR".into());
                }
                Ok(Complex::real(
                    args[0].re * self.env.angle_unit.to_rad(args[1].re).cos(),
                ))
            }
            _ => Err("Syntax ERROR".into()),
        }
    }
}

fn adaptive_simpson<F>(f: &F, mut a: f64, mut b: f64, tol: f64, max_depth: usize) -> Result<f64, String>
where
    F: Fn(f64) -> Result<f64, String>,
{
    if (a - b).abs() < 1e-15 {
        return Ok(0.0);
    }
    let sign = if a > b { -1.0 } else { 1.0 };
    if a > b {
        std::mem::swap(&mut a, &mut b);
    }
    let fa = f(a)?;
    let fb = f(b)?;
    let fm = f((a + b) / 2.0)?;
    let whole = (b - a) / 6.0 * (fa + 4.0 * fm + fb);

    fn rec<F: Fn(f64) -> Result<f64, String>>(
        f: &F,
        lo: f64,
        hi: f64,
        flo: f64,
        fhi: f64,
        fmid: f64,
        s_whole: f64,
        eps: f64,
        depth: usize,
    ) -> Result<f64, String> {
        let mid = (lo + hi) / 2.0;
        let flm = f((lo + mid) / 2.0)?;
        let frm = f((mid + hi) / 2.0)?;
        let left = (mid - lo) / 6.0 * (flo + 4.0 * flm + fmid);
        let right = (hi - mid) / 6.0 * (fmid + 4.0 * frm + fhi);
        let delta = left + right - s_whole;
        if depth == 0 || delta.abs() <= 15.0 * eps {
            return Ok(left + right + delta / 15.0);
        }
        Ok(
            rec(f, lo, mid, flo, fmid, flm, left, eps / 2.0, depth - 1)?
                + rec(f, mid, hi, fmid, fhi, frm, right, eps / 2.0, depth - 1)?,
        )
    }

    let val = sign * rec(f, a, b, fa, fb, fm, whole, tol, max_depth)?;
    if !val.is_finite() {
        return Err("Math ERROR".into());
    }
    Ok(val)
}

pub fn solve_equation(expr: &str, initial_x: f64, env: &EvalEnv) -> Result<f64, String> {
    let tokens = tokenize(expr)?;
    let (lhs, rhs) = if let Some(idx) = find_top_level_op(&tokens, "=") {
        (&tokens[..idx], Some(&tokens[idx + 1..]))
    } else {
        (&tokens[..], None)
    };
    let eval_diff = |x: f64| -> Result<f64, String> {
        let mut sub = env.clone();
        sub.complex_mode = false;
        sub.vars.insert("X".into(), Complex::real(x));
        let l = eval_real_tokens(lhs, &sub)?;
        let r = match rhs {
            Some(rt) if !rt.is_empty() => eval_real_tokens(rt, &sub)?,
            _ => 0.0,
        };
        Ok(l - r)
    };

    let seeds = [initial_x, 0.0, 1.0, -1.0, 2.0, -2.0, 5.0, -5.0, 10.0, -10.0];
    for &seed in &seeds {
        let mut x = seed;
        for _ in 0..60 {
            let Ok(fx) = eval_diff(x) else { break };
            if !fx.is_finite() {
                break;
            }
            if fx.abs() < 1e-10 {
                return Ok(clean_zero(x));
            }
            let h = 1e-6_f64.max(x.abs() * 1e-6);
            let (Ok(fp), Ok(fm)) = (eval_diff(x + h), eval_diff(x - h)) else {
                break;
            };
            let dfx = (fp - fm) / (2.0 * h);
            if !dfx.is_finite() || dfx.abs() < 1e-14 {
                x += 0.137;
                continue;
            }
            let step = (fx / dfx).clamp(-50.0, 50.0);
            x -= step;
        }
    }
    Err("Can't Solve".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_fraction_and_radicals() {
        let env = EvalEnv::default();
        let res = evaluate_expression("√(9) + 1/2", &env).unwrap();
        match res {
            EvalResult::Real { exact, .. } => {
                assert_eq!(exact.unwrap().display_text(), "7/2");
            }
            _ => panic!("expected real"),
        }
        let res2 = evaluate_expression("√(4/25)", &env).unwrap();
        match res2 {
            EvalResult::Real { exact, .. } => {
                assert_eq!(exact.unwrap().display_text(), "2/5");
            }
            _ => panic!("expected real"),
        }
        let res3 = evaluate_expression("sin(30)", &env).unwrap();
        match res3 {
            EvalResult::Real { exact, .. } => {
                assert_eq!(exact.unwrap().display_text(), "1/2");
            }
            _ => panic!("expected real"),
        }
        let res4 = evaluate_expression("sin(45)", &env).unwrap();
        match res4 {
            EvalResult::Real { exact, .. } => {
                assert_eq!(exact.unwrap().display_text(), "√2/2");
            }
            _ => panic!("expected real"),
        }
    }

    #[test]
    fn number_theory_and_calculus() {
        let env = EvalEnv::default();
        assert_eq!(prime_factorize(360.0).unwrap(), "2³×3²×5");
        assert_eq!(to_dms(12.5).unwrap(), "12°30′0″");

        let g = eval_real_expression("gcd(48, 180)", &env).unwrap();
        assert_eq!(g, 12.0);

        let dr = evaluate_expression("17 ÷R 5", &env).unwrap();
        match dr {
            EvalResult::DivRem { q, r } => {
                assert_eq!((q, r), (3, 2));
            }
            _ => panic!("expected divrem"),
        }

        let integ = evaluate_expression("integ(x^2, 0, 1)", &env).unwrap();
        match integ {
            EvalResult::Real { exact, .. } => {
                assert_eq!(exact.unwrap().display_text(), "1/3");
            }
            _ => panic!("expected real"),
        }

        let deriv = eval_real_expression("deriv(x^3, 2)", &env).unwrap();
        assert!((deriv - 12.0).abs() < 1e-7);

        let root = solve_equation("2x + 5 = 17", 0.0, &env).unwrap();
        assert!((root - 6.0).abs() < 1e-8);
    }

    #[test]
    fn complex_arithmetic() {
        let mut env = EvalEnv::default();
        env.complex_mode = true;
        let v = evaluate_expression("(1+i)(1-i)", &env).unwrap();
        match v {
            EvalResult::Real { value, .. } => assert!((value - 2.0).abs() < 1e-9),
            _ => panic!("expected real 2"),
        }
    }
}

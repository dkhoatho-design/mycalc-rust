use crate::math::{
    clean_zero, format_complex, format_decimal, format_exact_or_dec, gcd_i64, AngleUnit, Complex,
};

pub fn parse_num(raw: &str) -> f64 {
    let s = raw.trim().replace('−', "-").replace(',', ".");
    if s.is_empty() {
        return 0.0;
    }
    if let Some((n, d)) = s.split_once('/') {
        if let (Ok(nv), Ok(dv)) = (n.trim().parse::<f64>(), d.trim().parse::<f64>()) {
            if dv != 0.0 {
                return nv / dv;
            }
        }
    }
    s.parse::<f64>().unwrap_or(0.0)
}

pub fn fmt_val(v: f64) -> String {
    format_exact_or_dec(v, 7)
}

pub fn fmt_money(x: f64) -> String {
    if !x.is_finite() {
        return "Math ERROR".into();
    }
    let neg = x < 0.0;
    let rounded = (x.abs() * 100.0).round() / 100.0;
    let s = format!("{:.2}", rounded);
    let (int_part, dec_part) = s.split_once('.').unwrap_or((&s, "00"));
    let mut grouped = String::new();
    for (idx, ch) in int_part.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let int_fmt: String = grouped.chars().rev().collect();
    let sign = if neg { "−" } else { "" };
    if dec_part == "00" {
        format!("{}{}", sign, int_fmt)
    } else {
        format!("{}{}.{}", sign, int_fmt, dec_part.trim_end_matches('0'))
    }
}

pub fn fmt_pt(p: &[f64]) -> String {
    let inner: Vec<String> = p.iter().map(|&c| fmt_val(clean_zero(c))).collect();
    format!("({})", inner.join(" ; "))
}

// ---------- Equations & Systems ----------
pub fn solve_quadratic(a: f64, b: f64, c: f64) -> Vec<(String, String)> {
    if a.abs() < 1e-14 {
        if b.abs() < 1e-14 {
            return vec![(
                "Kết luận".into(),
                if c.abs() < 1e-14 {
                    "Vô số nghiệm".into()
                } else {
                    "Vô nghiệm".into()
                },
            )];
        }
        return vec![("x =".into(), fmt_val(-c / b))];
    }
    let delta = b * b - 4.0 * a * c;
    let mut rows = Vec::new();
    if delta.abs() < 1e-12 {
        rows.push(("Nghiệm kép x =".into(), fmt_val(-b / (2.0 * a))));
    } else if delta > 0.0 {
        let sq = delta.sqrt();
        rows.push(("x₁ =".into(), fmt_val((-b + sq) / (2.0 * a))));
        rows.push(("x₂ =".into(), fmt_val((-b - sq) / (2.0 * a))));
    } else {
        let re = -b / (2.0 * a);
        let im = (-delta).sqrt() / (2.0 * a).abs();
        rows.push((
            "x₁ =".into(),
            format_complex(Complex::new(re, im), true, false, AngleUnit::Deg),
        ));
        rows.push((
            "x₂ =".into(),
            format_complex(Complex::new(re, -im), true, false, AngleUnit::Deg),
        ));
    }
    let xv = -b / (2.0 * a);
    let yv = a * xv * xv + b * xv + c;
    rows.push((
        if a > 0.0 { "Cực tiểu tại x =" } else { "Cực đại tại x =" }.into(),
        fmt_val(xv),
    ));
    rows.push((
        if a > 0.0 { "y_min =" } else { "y_max =" }.into(),
        fmt_val(yv),
    ));
    rows
}

fn solve_cubic_roots(a: f64, b: f64, c: f64, d: f64) -> (Vec<f64>, Vec<Complex>) {
    let p = (3.0 * a * c - b * b) / (3.0 * a * a);
    let q = (2.0 * b * b * b - 9.0 * a * b * c + 27.0 * a * a * d) / (27.0 * a * a * a);
    let shift = -b / (3.0 * a);
    let disc = (q * q) / 4.0 + (p * p * p) / 27.0;
    if disc > 1e-12 {
        let sd = disc.sqrt();
        let u = (-q / 2.0 + sd).cbrt();
        let v = (-q / 2.0 - sd).cbrt();
        let x1 = clean_zero(u + v + shift);
        let re = -(u + v) / 2.0 + shift;
        let im = (3.0_f64.sqrt() * (u - v) / 2.0).abs();
        (vec![x1], vec![Complex::new(re, im), Complex::new(re, -im)])
    } else if disc.abs() <= 1e-12 {
        let u = (-q / 2.0).cbrt();
        let mut roots = vec![
            clean_zero(2.0 * u + shift),
            clean_zero(-u + shift),
            clean_zero(-u + shift),
        ];
        roots.sort_by(|x, y| x.total_cmp(y));
        (roots, vec![])
    } else {
        let r = ((-p * p * p) / 27.0).sqrt();
        let phi = (-q / (2.0 * r)).clamp(-1.0, 1.0).acos();
        let t = 2.0 * r.cbrt();
        let mut roots = vec![
            clean_zero(t * (phi / 3.0).cos() + shift),
            clean_zero(t * ((phi + 2.0 * std::f64::consts::PI) / 3.0).cos() + shift),
            clean_zero(t * ((phi + 4.0 * std::f64::consts::PI) / 3.0).cos() + shift),
        ];
        roots.sort_by(|x, y| x.total_cmp(y));
        (roots, vec![])
    }
}

pub fn solve_cubic(a: f64, b: f64, c: f64, d: f64) -> Vec<(String, String)> {
    if a.abs() < 1e-14 {
        return solve_quadratic(b, c, d);
    }
    let (reals, comps) = solve_cubic_roots(a, b, c, d);
    let mut rows = Vec::new();
    for (i, r) in reals.iter().enumerate() {
        rows.push((format!("x{} =", i + 1), fmt_val(*r)));
    }
    for (i, z) in comps.iter().enumerate() {
        rows.push((
            format!("x{} =", reals.len() + i + 1),
            format_complex(*z, true, false, AngleUnit::Deg),
        ));
    }
    let d_delta = 4.0 * b * b - 12.0 * a * c;
    if d_delta > 1e-12 {
        let sq = d_delta.sqrt();
        let e1 = (-2.0 * b - sq) / (6.0 * a);
        let e2 = (-2.0 * b + sq) / (6.0 * a);
        let f = |x: f64| ((a * x + b) * x + c) * x + d;
        let (y1, y2) = (f(e1), f(e2));
        let (xm, ym, xn, yn) = if y1 >= y2 {
            (e1, y1, e2, y2)
        } else {
            (e2, y2, e1, y1)
        };
        rows.push(("Cực đại (x; y):".into(), fmt_pt(&[xm, ym])));
        rows.push(("Cực tiểu (x; y):".into(), fmt_pt(&[xn, yn])));
    }
    rows
}

pub fn solve_linear2(a1: f64, b1: f64, c1: f64, a2: f64, b2: f64, c2: f64) -> Vec<(String, String)> {
    let d = a1 * b2 - a2 * b1;
    let dx = c1 * b2 - c2 * b1;
    let dy = a1 * c2 - a2 * c1;
    if d.abs() < 1e-12 {
        return vec![(
            "Kết luận".into(),
            if dx.abs() < 1e-12 && dy.abs() < 1e-12 {
                "Vô số nghiệm".into()
            } else {
                "Vô nghiệm".into()
            },
        )];
    }
    vec![("x =".into(), fmt_val(dx / d)), ("y =".into(), fmt_val(dy / d))]
}

pub fn solve_linear3(mut m: [[f64; 4]; 3]) -> Vec<(String, String)> {
    for col in 0..3 {
        let mut pivot = col;
        for r in (col + 1)..3 {
            if m[r][col].abs() > m[pivot][col].abs() {
                pivot = r;
            }
        }
        if m[pivot][col].abs() < 1e-12 {
            continue;
        }
        m.swap(col, pivot);
        for r in (col + 1)..3 {
            let factor = m[r][col] / m[col][col];
            for k in col..4 {
                m[r][k] -= factor * m[col][k];
            }
        }
    }
    for r in 0..3 {
        let zero = m[r][0].abs() < 1e-11 && m[r][1].abs() < 1e-11 && m[r][2].abs() < 1e-11;
        if zero && m[r][3].abs() > 1e-10 {
            return vec![("Kết luận".into(), "Vô nghiệm".into())];
        }
        if zero {
            return vec![("Kết luận".into(), "Vô số nghiệm".into())];
        }
    }
    let mut sol = [0.0; 3];
    for r in (0..3).rev() {
        if m[r][r].abs() < 1e-12 {
            return vec![("Kết luận".into(), "Vô số nghiệm".into())];
        }
        let mut sum = m[r][3];
        for k in (r + 1)..3 {
            sum -= m[r][k] * sol[k];
        }
        sol[r] = sum / m[r][r];
    }
    vec![
        ("x =".into(), fmt_val(sol[0])),
        ("y =".into(), fmt_val(sol[1])),
        ("z =".into(), fmt_val(sol[2])),
    ]
}

// ---------- Polynomial Inequalities ----------
pub fn solve_inequality(degree: usize, coeffs: &[f64], op: &str) -> String {
    let strict = op == ">" || op == "<";
    let want_pos = op == ">" || op == ">=";
    let eval_p = |x: f64| -> f64 {
        if degree == 2 {
            (coeffs[0] * x + coeffs[1]) * x + coeffs[2]
        } else {
            ((coeffs[0] * x + coeffs[1]) * x + coeffs[2]) * x + coeffs[3]
        }
    };

    let mut roots: Vec<f64> = Vec::new();
    if degree == 2 {
        let (a, b, c) = (coeffs[0], coeffs[1], coeffs[2]);
        if a.abs() < 1e-14 {
            if b.abs() < 1e-14 {
                let ok = if want_pos {
                    if strict { c > 0.0 } else { c >= 0.0 }
                } else if strict {
                    c < 0.0
                } else {
                    c <= 0.0
                };
                return if ok { "Mọi x ∈ ℝ".into() } else { "Vô nghiệm (∅)".into() };
            }
            roots.push(-c / b);
        } else {
            let delta = b * b - 4.0 * a * c;
            if delta > 1e-12 {
                let sq = delta.sqrt();
                roots.push((-b - sq) / (2.0 * a));
                roots.push((-b + sq) / (2.0 * a));
            } else if delta.abs() <= 1e-12 {
                roots.push(-b / (2.0 * a));
            }
        }
    } else {
        if coeffs[0].abs() < 1e-14 {
            return solve_inequality(2, &coeffs[1..4], op);
        }
        roots = solve_cubic_roots(coeffs[0], coeffs[1], coeffs[2], coeffs[3]).0;
    }

    roots.sort_by(|x, y| x.total_cmp(y));
    let mut uniq = Vec::new();
    for r in roots {
        if uniq.last().map_or(true, |last: &f64| (r - last).abs() > 1e-8) {
            uniq.push(r);
        }
    }

    let mut bounds = vec![f64::NEG_INFINITY];
    bounds.extend(uniq.iter().copied());
    bounds.push(f64::INFINITY);

    let mut segs: Vec<(f64, f64, bool, bool)> = Vec::new();
    for w in bounds.windows(2) {
        let (lo, hi) = (w[0], w[1]);
        let sample = if lo.is_infinite() && hi.is_infinite() {
            0.0
        } else if lo.is_infinite() {
            hi - 1.0
        } else if hi.is_infinite() {
            lo + 1.0
        } else {
            (lo + hi) / 2.0
        };
        let v = eval_p(sample);
        if (want_pos && v > 0.0) || (!want_pos && v < 0.0) {
            segs.push((lo, hi, !strict && lo.is_finite(), !strict && hi.is_finite()));
        }
    }

    let mut merged: Vec<(f64, f64, bool, bool)> = Vec::new();
    for seg in segs {
        if let Some(last) = merged.last_mut() {
            if !strict && (last.1 - seg.0).abs() < 1e-9 {
                last.1 = seg.1;
                last.3 = seg.3;
                continue;
            }
        }
        merged.push(seg);
    }

    let mut isolated = Vec::new();
    if !strict {
        for &r in &uniq {
            if !merged.iter().any(|s| r >= s.0 - 1e-9 && r <= s.1 + 1e-9) {
                isolated.push(r);
            }
        }
    }

    if merged.len() == 1 && merged[0].0.is_infinite() && merged[0].1.is_infinite() {
        return "Mọi x ∈ ℝ".into();
    }
    if merged.is_empty() && isolated.is_empty() {
        return "Vô nghiệm (∅)".into();
    }
    if strict
        && merged.len() == 2
        && merged[0].0.is_infinite()
        && merged[1].1.is_infinite()
        && (merged[0].1 - merged[1].0).abs() < 1e-8
    {
        return format!("x ≠ {}", fmt_val(merged[0].1));
    }

    let mut parts: Vec<String> = merged
        .into_iter()
        .map(|(lo, hi, li, hi_i)| {
            if lo.is_infinite() {
                format!("x {} {}", if hi_i { "≤" } else { "<" }, fmt_val(hi))
            } else if hi.is_infinite() {
                format!("x {} {}", if li { "≥" } else { ">" }, fmt_val(lo))
            } else {
                format!(
                    "{} {} x {} {}",
                    fmt_val(lo),
                    if li { "≤" } else { "<" },
                    if hi_i { "≤" } else { "<" },
                    fmt_val(hi)
                )
            }
        })
        .collect();
    for pt in isolated {
        parts.push(format!("x = {}", fmt_val(pt)));
    }
    parts.join("  hoặc  ")
}

// ---------- Matrices (2x2 & 3x3) ----------
pub fn mat_add(a: &[Vec<f64>], b: &[Vec<f64>], sign: f64) -> Vec<Vec<f64>> {
    a.iter()
        .enumerate()
        .map(|(i, r)| {
            r.iter()
                .enumerate()
                .map(|(j, &v)| clean_zero(v + sign * b[i][j]))
                .collect()
        })
        .collect()
}

pub fn mat_mul(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    let mut out = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut s = 0.0;
            for k in 0..n {
                s += a[i][k] * b[k][j];
            }
            out[i][j] = clean_zero(s);
        }
    }
    out
}

pub fn mat_transpose(a: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let n = a.len();
    (0..n).map(|i| (0..n).map(|j| a[j][i]).collect()).collect()
}

pub fn mat_det(a: &[Vec<f64>]) -> f64 {
    if a.len() == 2 {
        return clean_zero(a[0][0] * a[1][1] - a[0][1] * a[1][0]);
    }
    let (a0, a1, a2) = (&a[0], &a[1], &a[2]);
    clean_zero(
        a0[0] * (a1[1] * a2[2] - a1[2] * a2[1])
            - a0[1] * (a1[0] * a2[2] - a1[2] * a2[0])
            + a0[2] * (a1[0] * a2[1] - a1[1] * a2[0]),
    )
}

pub fn mat_inv(a: &[Vec<f64>]) -> Result<Vec<Vec<f64>>, String> {
    let det = mat_det(a);
    if det.abs() < 1e-12 {
        return Err("Ma trận không khả nghịch (det = 0)".into());
    }
    if a.len() == 2 {
        return Ok(vec![
            vec![clean_zero(a[1][1] / det), clean_zero(-a[0][1] / det)],
            vec![clean_zero(-a[1][0] / det), clean_zero(a[0][0] / det)],
        ]);
    }
    let (r0, r1, r2) = (&a[0], &a[1], &a[2]);
    let cof = vec![
        vec![
            r1[1] * r2[2] - r1[2] * r2[1],
            -(r1[0] * r2[2] - r1[2] * r2[0]),
            r1[0] * r2[1] - r1[1] * r2[0],
        ],
        vec![
            -(r0[1] * r2[2] - r0[2] * r2[1]),
            r0[0] * r2[2] - r0[2] * r2[0],
            -(r0[0] * r2[1] - r0[1] * r2[0]),
        ],
        vec![
            r0[1] * r1[2] - r0[2] * r1[1],
            -(r0[0] * r1[2] - r0[2] * r1[0]),
            r0[0] * r1[1] - r0[1] * r1[0],
        ],
    ];
    let tr = mat_transpose(&cof);
    Ok(tr
        .into_iter()
        .map(|row| row.into_iter().map(|v| clean_zero(v / det)).collect())
        .collect())
}

// ---------- Vectors (2D & 3D Oxyz) ----------
fn v_sub(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}
fn v_add(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}
fn v_scale(a: &[f64], k: f64) -> Vec<f64> {
    a.iter().map(|x| x * k).collect()
}
fn v_dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn v_len(a: &[f64]) -> f64 {
    v_dot(a, a).sqrt()
}
fn v_cross3(a: &[f64], b: &[f64]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn vector_summary(a: &[f64], b: &[f64], unit: AngleUnit) -> Vec<(String, String)> {
    let dot = v_dot(a, b);
    let la = v_len(a);
    let lb = v_len(b);
    let sum = v_add(a, b);
    let mut rows = vec![("u · v (vô hướng)".into(), fmt_val(dot))];
    if a.len() == 3 {
        let cr = v_cross3(a, b);
        rows.push(("[u, v] (có hướng)".into(), fmt_pt(&cr)));
    }
    rows.push(("|u| ; |v|".into(), format!("{} ; {}", fmt_val(la), fmt_val(lb))));
    if la > 1e-12 && lb > 1e-12 {
        let cos_t = (dot / (la * lb)).clamp(-1.0, 1.0);
        let ang = unit.from_rad(cos_t.acos());
        let sym = if unit == AngleUnit::Deg { "°" } else { unit.label() };
        rows.push(("Góc (u, v)".into(), format!("{}{}", format_decimal(ang, 6), sym)));
    }
    rows.push(("u + v".into(), fmt_pt(&sum)));
    if la > 1e-12 && lb > 1e-12 && dot.abs() < 1e-10 {
        rows.push(("Nhận xét".into(), "u ⊥ v (Vuông góc)".into()));
    }
    rows
}

// ---------- Statistics (1-Variable) ----------
pub struct StatSummary {
    pub n: usize,
    pub sum_x: f64,
    pub sum_x2: f64,
    pub mean: f64,
    pub var_pop: f64,
    pub sd_pop: f64,
    pub var_samp: f64,
    pub sd_samp: f64,
    pub min: f64,
    pub q1: f64,
    pub med: f64,
    pub q3: f64,
    pub max: f64,
}

pub fn compute_stats(entries: &[(f64, usize)]) -> Result<StatSummary, String> {
    let mut expanded = Vec::new();
    let mut n = 0usize;
    let mut sum_x = 0.0;
    let mut sum_x2 = 0.0;
    for &(x, f) in entries {
        if !x.is_finite() || f == 0 {
            continue;
        }
        n += f;
        sum_x += x * (f as f64);
        sum_x2 += x * x * (f as f64);
        for _ in 0..f.min(5000) {
            expanded.push(x);
        }
    }
    if n == 0 {
        return Err("Chưa có dữ liệu".into());
    }
    expanded.sort_by(|a, b| a.total_cmp(b));
    let mean = sum_x / (n as f64);
    let var_pop = (sum_x2 / (n as f64) - mean * mean).max(0.0);
    let sd_pop = var_pop.sqrt();
    let var_samp = if n > 1 {
        ((sum_x2 - (n as f64) * mean * mean) / ((n - 1) as f64)).max(0.0)
    } else {
        0.0
    };
    let sd_samp = var_samp.sqrt();

    fn median_of(arr: &[f64]) -> f64 {
        let m = arr.len();
        if m == 0 {
            0.0
        } else if m % 2 == 1 {
            arr[m / 2]
        } else {
            (arr[m / 2 - 1] + arr[m / 2]) / 2.0
        }
    }

    let med = median_of(&expanded);
    let mid = expanded.len() / 2;
    let lower = &expanded[..mid];
    let upper = if expanded.len() % 2 == 1 {
        &expanded[mid + 1..]
    } else {
        &expanded[mid..]
    };
    let q1 = if lower.is_empty() { expanded[0] } else { median_of(lower) };
    let q3 = if upper.is_empty() {
        *expanded.last().unwrap()
    } else {
        median_of(upper)
    };

    Ok(StatSummary {
        n,
        sum_x,
        sum_x2,
        mean,
        var_pop,
        sd_pop,
        var_samp,
        sd_samp,
        min: expanded[0],
        q1,
        med,
        q3,
        max: *expanded.last().unwrap(),
    })
}

// ---------- Base-N ----------
pub fn parse_base_n(s: &str, base: u32) -> Result<i32, String> {
    let clean: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.is_empty() {
        return Ok(0);
    }
    if base == 10 {
        clean.parse::<i32>().map_err(|_| "Giá trị không hợp lệ".into())
    } else {
        u32::from_str_radix(&clean, base)
            .map(|u| u as i32)
            .map_err(|_| "Giá trị không hợp lệ".into())
    }
}

pub fn format_base_n(n: i32, base: u32) -> String {
    match base {
        10 => n.to_string(),
        16 => format!("{:X}", n as u32),
        8 => format!("{:o}", n as u32),
        2 => {
            let b = format!("{:b}", n as u32);
            let mut out = String::new();
            for (i, ch) in b.chars().rev().enumerate() {
                if i > 0 && i % 4 == 0 {
                    out.push(' ');
                }
                out.push(ch);
            }
            out.chars().rev().collect()
        }
        _ => n.to_string(),
    }
}

// ---------- TVM (Toán Tài Chính) ----------
pub fn tvm_simple(p: f64, r_pct: f64, n: f64) -> Result<Vec<(String, String)>, String> {
    if p < 0.0 || n < 0.0 {
        return Err("Vốn và số kỳ phải ≥ 0".into());
    }
    let interest = p * (r_pct / 100.0) * n;
    let total = p + interest;
    Ok(vec![
        ("Tiền lãi đơn I".into(), fmt_money(interest)),
        ("Tổng nhận (Gốc + Lãi)".into(), fmt_money(total)),
    ])
}

pub fn tvm_compound(
    mode: usize, // 0=FV, 1=PV, 2=n
    v1: f64,
    r_pct: f64,
    n: f64,
    m: f64,
    v2: f64,
) -> Result<Vec<(String, String)>, String> {
    if m <= 0.0 {
        return Err("Số lần ghép m phải > 0".into());
    }
    let rate = (r_pct / 100.0) / m;
    match mode {
        0 => {
            let fv = v1 * (1.0 + rate).powf(n * m);
            let interest = fv - v1;
            let growth = if v1 > 0.0 { (fv / v1 - 1.0) * 100.0 } else { 0.0 };
            Ok(vec![
                ("Tổng nhận (FV)".into(), fmt_money(fv)),
                ("Tiền lãi kép (I)".into(), fmt_money(interest)),
                ("Tăng trưởng".into(), format!("+{}%", format_decimal(growth, 5))),
            ])
        }
        1 => {
            let factor = (1.0 + rate).powf(n * m);
            if factor <= 0.0 {
                return Err("Lãi suất không hợp lệ".into());
            }
            let pv = v1 / factor;
            Ok(vec![
                ("Vốn gốc cần có (PV)".into(), fmt_money(pv)),
                ("Tiền lãi sinh ra".into(), fmt_money(v1 - pv)),
            ])
        }
        _ => {
            if v1 <= 0.0 || v2 <= v1 || rate <= 0.0 {
                return Err("Cần FV > PV > 0 và lãi suất r > 0".into());
            }
            let periods = (v2 / v1).ln() / (m * (1.0 + rate).ln());
            Ok(vec![
                ("Số kỳ cần thiết (n)".into(), format!("{} kỳ", format_decimal(periods, 6))),
                ("Làm tròn lên".into(), format!("{} kỳ", periods.ceil() as i64)),
            ])
        }
    }
}

pub fn tvm_periodic(is_loan: bool, amount: f64, r_pct: f64, n: f64) -> Result<Vec<(String, String)>, String> {
    if amount <= 0.0 || n <= 0.0 {
        return Err("Số tiền và số kỳ phải > 0".into());
    }
    let r = r_pct / 100.0;
    if is_loan {
        let pmt = if r.abs() < 1e-12 {
            amount / n
        } else {
            let pw = (1.0 + r).powf(n);
            (amount * r * pw) / (pw - 1.0)
        };
        let total_paid = pmt * n;
        Ok(vec![
            ("Số tiền TT mỗi kỳ (PMT)".into(), fmt_money(pmt)),
            ("Tổng tiền phải trả".into(), fmt_money(total_paid)),
            ("Tổng tiền lãi vay".into(), fmt_money(total_paid - amount)),
        ])
    } else {
        let fv_end = if r.abs() < 1e-12 {
            amount * n
        } else {
            amount * (((1.0 + r).powf(n) - 1.0) / r)
        };
        let fv_begin = fv_end * (1.0 + r);
        Ok(vec![
            ("Nhận cuối (Gửi đầu kỳ)".into(), fmt_money(fv_begin)),
            ("Nhận cuối (Gửi cuối kỳ)".into(), fmt_money(fv_end)),
            ("Tổng gốc đã góp".into(), fmt_money(amount * n)),
        ])
    }
}

// ---------- GEOM (Hình học Oxy & Oxyz) ----------
pub fn geom_dist_points(a: [f64; 3], b: [f64; 3]) -> Vec<(String, String)> {
    let ab = v_sub(&b, &a);
    let dist = v_len(&ab);
    let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
    vec![
        ("Khoảng cách AB".into(), fmt_val(dist)),
        ("Trung điểm M".into(), fmt_pt(&mid)),
        ("Vectơ AB".into(), fmt_pt(&ab)),
    ]
}

pub fn geom_dist_pt_line2(m: [f64; 2], a: f64, b: f64, c: f64) -> Result<Vec<(String, String)>, String> {
    let den = a.hypot(b);
    if den < 1e-12 {
        return Err("Cần (a, b) ≠ (0, 0)".into());
    }
    let val = a * m[0] + b * m[1] + c;
    let dist = val.abs() / den;
    let t = -val / (a * a + b * b);
    let h = [m[0] + a * t, m[1] + b * t];
    Ok(vec![
        ("d(M, Δ)".into(), fmt_val(dist)),
        ("Hình chiếu H".into(), fmt_pt(&h)),
    ])
}

pub fn geom_dist_pt_plane3(m: [f64; 3], a: f64, b: f64, c: f64, d: f64) -> Result<Vec<(String, String)>, String> {
    let den = (a * a + b * b + c * c).sqrt();
    if den < 1e-12 {
        return Err("VTPT (A, B, C) ≠ (0, 0, 0)".into());
    }
    let val = a * m[0] + b * m[1] + c * m[2] + d;
    let dist = val.abs() / den;
    let t = -val / (a * a + b * b + c * c);
    let h = [m[0] + a * t, m[1] + b * t, m[2] + c * t];
    Ok(vec![
        ("d(M, (P))".into(), fmt_val(dist)),
        ("Hình chiếu H".into(), fmt_pt(&h)),
    ])
}

pub fn geom_dist_pt_line3(m: [f64; 3], p0: [f64; 3], u: [f64; 3]) -> Result<Vec<(String, String)>, String> {
    let ul = v_len(&u);
    if ul < 1e-12 {
        return Err("VTCP u ≠ (0, 0, 0)".into());
    }
    let p0m = v_sub(&m, &p0);
    let cr = v_cross3(&p0m, &u);
    let dist = v_len(&cr) / ul;
    let t = v_dot(&p0m, &u) / (ul * ul);
    let h = v_add(&p0, &v_scale(&u, t));
    Ok(vec![
        ("d(M, d)".into(), fmt_val(dist)),
        ("Hình chiếu H".into(), fmt_pt(&h)),
    ])
}

pub fn geom_angle(u: [f64; 3], v: [f64; 3], is_line_plane: bool, unit: AngleUnit) -> Result<Vec<(String, String)>, String> {
    let (lu, lv) = (v_len(&u), v_len(&v));
    if lu < 1e-12 || lv < 1e-12 {
        return Err("Vectơ phải khác 0".into());
    }
    let ratio = (v_dot(&u, &v).abs() / (lu * lv)).min(1.0);
    let rad = if is_line_plane { ratio.asin() } else { ratio.acos() };
    let ang = unit.from_rad(rad);
    let sym = if unit == AngleUnit::Deg { "°" } else { unit.label() };
    let mut rows = vec![
        ("Góc φ".into(), format!("{}{}", format_decimal(ang, 6), sym)),
        (if is_line_plane { "sin φ" } else { "cos φ" }.into(), fmt_val(ratio)),
    ];
    let is_perp = if is_line_plane { (ratio - 1.0).abs() < 1e-10 } else { ratio < 1e-10 };
    let is_par = if is_line_plane { ratio < 1e-10 } else { (ratio - 1.0).abs() < 1e-10 };
    if is_perp {
        rows.push(("Nhận xét".into(), "Vuông góc (90°)".into()));
    } else if is_par {
        rows.push(("Nhận xét".into(), "Song song / Cùng phương (0°)".into()));
    }
    Ok(rows)
}

pub fn geom_plane_3pts(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Result<Vec<(String, String)>, String> {
    let ab = v_sub(&b, &a);
    let ac = v_sub(&c, &a);
    let n = v_cross3(&ab, &ac);
    if v_len(&n) < 1e-12 {
        return Err("3 điểm thẳng hàng".into());
    }
    let (mut nx, mut ny, mut nz) = (n[0], n[1], n[2]);
    let mut d = -(nx * a[0] + ny * a[1] + nz * a[2]);
    let arr = [nx, ny, nz, d];
    if arr.iter().all(|v| (v - v.round()).abs() < 1e-8) {
        let ints: Vec<i64> = arr.iter().map(|v| v.round() as i64).collect();
        let g = ints.iter().fold(0_i64, |acc, &v| gcd_i64(acc, v));
        if g > 1 {
            nx = (ints[0] / g) as f64;
            ny = (ints[1] / g) as f64;
            nz = (ints[2] / g) as f64;
            d = (ints[3] / g) as f64;
        }
    }
    let lead = [nx, ny, nz].into_iter().find(|v| v.abs() > 1e-10).unwrap_or(1.0);
    if lead < 0.0 {
        nx = -nx;
        ny = -ny;
        nz = -nz;
        d = -d;
    }
    let mut eq = String::new();
    for (coef, name) in [(nx, "x"), (ny, "y"), (nz, "z"), (d, "")] {
        if coef.abs() < 1e-10 {
            continue;
        }
        let first = eq.is_empty();
        let sign = if coef < 0.0 {
            if first { "−" } else { " − " }
        } else if first {
            ""
        } else {
            " + "
        };
        let ac = coef.abs();
        let num = if !name.is_empty() && (ac - 1.0).abs() < 1e-10 {
            String::new()
        } else {
            fmt_val(ac)
        };
        eq.push_str(&format!("{}{}{}", sign, num, name));
    }
    Ok(vec![
        ("VTPT n".into(), fmt_pt(&[nx, ny, nz])),
        ("PT (P)".into(), format!("{} = 0", eq)),
    ])
}

pub fn geom_rel_lines2(a1: f64, b1: f64, c1: f64, a2: f64, b2: f64, c2: f64, unit: AngleUnit) -> Result<Vec<(String, String)>, String> {
    if a1.hypot(b1) < 1e-12 || a2.hypot(b2) < 1e-12 {
        return Err("Hệ số (a, b) phải khác (0, 0)".into());
    }
    let det = a1 * b2 - a2 * b1;
    if det.abs() < 1e-12 {
        if (a1 * c2 - a2 * c1).abs() < 1e-10 && (b1 * c2 - b2 * c1).abs() < 1e-10 {
            return Ok(vec![("Vị trí TĐ".into(), "Trùng nhau (Δ₁ ≡ Δ₂)".into())]);
        }
        let pt = if a1.abs() >= b1.abs() { [-c1 / a1, 0.0] } else { [0.0, -c1 / b1] };
        let dist = (a2 * pt[0] + b2 * pt[1] + c2).abs() / a2.hypot(b2);
        return Ok(vec![
            ("Vị trí TĐ".into(), "Song song (Δ₁ ∥ Δ₂)".into()),
            ("Khoảng cách".into(), fmt_val(dist)),
        ]);
    }
    let x = clean_zero((b1 * c2 - b2 * c1) / det);
    let y = clean_zero((c1 * a2 - c2 * a1) / det);
    let cos_v = ((a1 * a2 + b1 * b2).abs() / (a1.hypot(b1) * a2.hypot(b2))).min(1.0);
    let ang = unit.from_rad(cos_v.acos());
    let sym = if unit == AngleUnit::Deg { "°" } else { unit.label() };
    Ok(vec![
        ("Vị trí TĐ".into(), if cos_v < 1e-10 { "Cắt nhau & Vuông góc" } else { "Cắt nhau" }.into()),
        ("Giao điểm I".into(), fmt_pt(&[x, y])),
        ("Góc".into(), format!("{}{}", format_decimal(ang, 5), sym)),
    ])
}

pub fn geom_rel_line_plane3(p0: [f64; 3], u: [f64; 3], a: f64, b: f64, c: f64, d: f64, unit: AngleUnit) -> Result<Vec<(String, String)>, String> {
    if v_len(&u) < 1e-12 || (a * a + b * b + c * c).sqrt() < 1e-12 {
        return Err("VTCP và VTPT phải khác 0".into());
    }
    let denom = a * u[0] + b * u[1] + c * u[2];
    let f0 = a * p0[0] + b * p0[1] + c * p0[2] + d;
    if denom.abs() < 1e-12 {
        if f0.abs() < 1e-10 {
            return Ok(vec![("Vị trí TĐ".into(), "Nằm trong (P) (d ⊂ (P))".into())]);
        }
        let dist = f0.abs() / (a * a + b * b + c * c).sqrt();
        return Ok(vec![
            ("Vị trí TĐ".into(), "Song song (d ∥ (P))".into()),
            ("Khoảng cách d".into(), fmt_val(dist)),
        ]);
    }
    let t = -f0 / denom;
    let i_pt = v_add(&p0, &v_scale(&u, t));
    let sin_v = (denom.abs() / (v_len(&u) * (a * a + b * b + c * c).sqrt())).min(1.0);
    let ang = unit.from_rad(sin_v.asin());
    let sym = if unit == AngleUnit::Deg { "°" } else { unit.label() };
    Ok(vec![
        ("Vị trí TĐ".into(), if (sin_v - 1.0).abs() < 1e-10 { "Cắt nhau & Vuông góc" } else { "Cắt nhau" }.into()),
        ("Giao điểm I".into(), fmt_pt(&i_pt)),
        ("Tham số t".into(), fmt_val(t)),
        ("Góc (d, (P))".into(), format!("{}{}", format_decimal(ang, 5), sym)),
    ])
}

pub fn geom_rel_lines3(p1: [f64; 3], u1: [f64; 3], p2: [f64; 3], u2: [f64; 3], unit: AngleUnit) -> Result<Vec<(String, String)>, String> {
    if v_len(&u1) < 1e-12 || v_len(&u2) < 1e-12 {
        return Err("VTCP u₁, u₂ phải khác 0".into());
    }
    let w = v_cross3(&u1, &u2);
    let w_len = v_len(&w);
    let p12 = v_sub(&p2, &p1);
    if w_len < 1e-10 {
        let cr = v_cross3(&p12, &u1);
        let dist = v_len(&cr) / v_len(&u1);
        return if dist < 1e-9 {
            Ok(vec![("Vị trí TĐ".into(), "Trùng nhau (d₁ ≡ d₂)".into())])
        } else {
            Ok(vec![
                ("Vị trí TĐ".into(), "Song song (d₁ ∥ d₂)".into()),
                ("Khoảng cách d".into(), fmt_val(dist)),
            ])
        };
    }
    let dist = v_dot(&p12, &w).abs() / w_len;
    let cos_v = (v_dot(&u1, &u2).abs() / (v_len(&u1) * v_len(&u2))).min(1.0);
    let ang = unit.from_rad(cos_v.acos());
    let sym = if unit == AngleUnit::Deg { "°" } else { unit.label() };
    if dist > 1e-8 {
        return Ok(vec![
            ("Vị trí TĐ".into(), if cos_v < 1e-10 { "Chéo nhau & Vuông góc" } else { "Chéo nhau" }.into()),
            ("Khoảng cách d".into(), fmt_val(dist)),
            ("Góc (d₁, d₂)".into(), format!("{}{}", format_decimal(ang, 5), sym)),
        ]);
    }
    let t = v_dot(&v_cross3(&p12, &u2), &w) / (w_len * w_len);
    let i_pt = v_add(&p1, &v_scale(&u1, t));
    Ok(vec![
        ("Vị trí TĐ".into(), if cos_v < 1e-10 { "Cắt nhau & Vuông góc" } else { "Cắt nhau" }.into()),
        ("Giao điểm I".into(), fmt_pt(&i_pt)),
        ("Góc (d₁, d₂)".into(), format!("{}{}", format_decimal(ang, 5), sym)),
    ])
}

pub fn geom_rel_planes3(a1: f64, b1: f64, c1: f64, d1: f64, a2: f64, b2: f64, c2: f64, d2: f64, unit: AngleUnit) -> Result<Vec<(String, String)>, String> {
    let (n1, n2) = ([a1, b1, c1], [a2, b2, c2]);
    if v_len(&n1) < 1e-12 || v_len(&n2) < 1e-12 {
        return Err("VTPT 2 mặt phẳng phải khác 0".into());
    }
    let cr = v_cross3(&n1, &n2);
    if v_len(&cr) < 1e-10 {
        let pt = if a1.abs() >= b1.abs() && a1.abs() >= c1.abs() {
            [-d1 / a1, 0.0, 0.0]
        } else if b1.abs() >= c1.abs() {
            [0.0, -d1 / b1, 0.0]
        } else {
            [0.0, 0.0, -d1 / c1]
        };
        let dist = (a2 * pt[0] + b2 * pt[1] + c2 * pt[2] + d2).abs() / v_len(&n2);
        return if dist < 1e-9 {
            Ok(vec![("Vị trí TĐ".into(), "Trùng nhau ((P) ≡ (Q))".into())])
        } else {
            Ok(vec![
                ("Vị trí TĐ".into(), "Song song ((P) ∥ (Q))".into()),
                ("Khoảng cách d".into(), fmt_val(dist)),
            ])
        };
    }
    let cos_v = (v_dot(&n1, &n2).abs() / (v_len(&n1) * v_len(&n2))).min(1.0);
    let ang = unit.from_rad(cos_v.acos());
    let sym = if unit == AngleUnit::Deg { "°" } else { unit.label() };
    Ok(vec![
        ("Vị trí TĐ".into(), if cos_v < 1e-10 { "Cắt nhau & Vuông góc" } else { "Cắt nhau theo giao tuyến" }.into()),
        ("Góc ((P), (Q))".into(), format!("{}{}", format_decimal(ang, 5), sym)),
        ("VTCP giao tuyến".into(), fmt_pt(&cr)),
    ])
}

// ---------- Formula Handbook ----------
pub struct FormulaEntry {
    pub subject: &'static str,
    pub level: &'static str,
    pub title: &'static str,
    pub body: &'static str,
}

pub const FORMULAS: &[FormulaEntry] = &[
    FormulaEntry {
        subject: "Toán",
        level: "THCS",
        title: "7 Hằng đẳng thức đáng nhớ",
        body: "(a ± b)² = a² ± 2ab + b² ;  a² − b² = (a − b)(a + b)\n(a ± b)³ = a³ ± 3a²b + 3ab² ± b³ ;  a³ ± b³ = (a ± b)(a² ∓ ab + b²)",
    },
    FormulaEntry {
        subject: "Toán",
        level: "THCS",
        title: "Phương trình bậc 2 & Vi-ét",
        body: "ax² + bx + c = 0 (a ≠ 0),  Δ = b² − 4ac\nx₁ + x₂ = −b/a  ;  x₁·x₂ = c/a",
    },
    FormulaEntry {
        subject: "Toán",
        level: "THPT",
        title: "Lượng giác & Mũ – Logarit",
        body: "sin²x + cos²x = 1 ; sin 2x = 2 sin x cos x\nlog_a(xy) = log_a x + log_a y ; log_a(b) = ln b / ln a",
    },
    FormulaEntry {
        subject: "Toán",
        level: "THPT",
        title: "Đạo hàm & Nguyên hàm cơ bản",
        body: "(x^n)′ = n·x^(n−1) ; (e^x)′ = e^x ; (ln x)′ = 1/x\n∫ x^n dx = x^(n+1)/(n+1) + C ; ∫ (1/x) dx = ln|x| + C",
    },
    FormulaEntry {
        subject: "Toán",
        level: "THPT",
        title: "Hình học không gian Oxyz",
        body: "d(M, (P)) = |Ax₀+By₀+Cz₀+D| / √(A²+B²+C²)\ncos(d₁, d₂) = |u₁·u₂| / (|u₁|·|u₂|)",
    },
    FormulaEntry {
        subject: "Vật Lý",
        level: "THCS/THPT",
        title: "Điện học & Dao động điều hòa",
        body: "I = U / R ; P = U·I = I²R ; Q = I²Rt\nT = 2π√(m/k) = 2π√(l/g) ; λ = v / f",
    },
    FormulaEntry {
        subject: "Hóa Học",
        level: "THCS/THPT",
        title: "Số mol, Nồng độ & pH",
        body: "n = m/M = V/24.79 (đkc) = C_M·V\nC% = (m_ct/m_dd)×100% ; pH = −log[H⁺]",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quadratic_and_ineq() {
        let q = solve_quadratic(1.0, -5.0, 6.0);
        assert_eq!(q[0].1, "3");
        assert_eq!(q[1].1, "2");
        assert_eq!(solve_inequality(2, &[1.0, -3.0, 2.0], ">"), "x < 1  hoặc  x > 2");
    }

    #[test]
    fn test_tvm_financial() {
        let s = tvm_simple(10_000_000.0, 6.0, 3.0).unwrap();
        assert_eq!(s[0].1, "1,800,000");
        assert_eq!(s[1].1, "11,800,000");

        let c = tvm_compound(0, 10_000_000.0, 7.0, 5.0, 1.0, 0.0).unwrap();
        assert_eq!(c[0].1, "14,025,517.31");

        let p = tvm_periodic(true, 10_000_000.0, 1.0, 12.0).unwrap();
        assert_eq!(p[0].1, "888,487.89");
    }

    #[test]
    fn test_geom_2d_3d() {
        let d = geom_dist_pt_plane3([1.0, 2.0, 3.0], 2.0, -1.0, 2.0, 3.0).unwrap();
        assert_eq!(d[0].1, "3");

        let a = geom_angle([1.0, 1.0, 0.0], [1.0, 0.0, 0.0], false, AngleUnit::Deg).unwrap();
        assert_eq!(a[0].1, "45°");
        assert_eq!(a[1].1, "√2/2");

        let rel = geom_rel_lines3(
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 2.0],
            [0.0, 1.0, 0.0],
            AngleUnit::Deg,
        )
        .unwrap();
        assert_eq!(rel[0].1, "Chéo nhau & Vuông góc");
        assert_eq!(rel[1].1, "2");
        assert_eq!(rel[2].1, "90°");
    }

    #[test]
    fn test_stats_and_matrix() {
        let st = compute_stats(&[(6.0, 1), (7.0, 1), (8.0, 1), (9.0, 1), (10.0, 1)]).unwrap();
        assert_eq!(st.n, 5);
        assert!((st.mean - 8.0).abs() < 1e-10);
        let det = mat_det(&[vec![1.0, 2.0], vec![3.0, 4.0]]);
        assert_eq!(det, -2.0);
    }
}

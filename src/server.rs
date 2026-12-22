use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use crate::json::{err_json, json_str, parse_form, rows_to_json};
use crate::math::{
    evaluate_expression, format_complex, format_decimal, prime_factorize, solve_equation, to_dms,
    AngleUnit, Complex, EvalEnv, EvalResult,
};
use crate::solvers::{
    compute_stats, fmt_val, format_base_n, geom_angle, geom_dist_points, geom_dist_pt_line2,
    geom_dist_pt_line3, geom_dist_pt_plane3, geom_plane_3pts, geom_rel_line_plane3,
    geom_rel_lines2, geom_rel_lines3, geom_rel_planes3, mat_add, mat_det, mat_inv, mat_mul,
    mat_transpose, parse_base_n, parse_num, solve_cubic, solve_inequality, solve_linear2,
    solve_linear3, solve_quadratic, tvm_compound, tvm_periodic, tvm_simple, vector_summary,
    FORMULAS,
};

const INDEX_HTML: &str = include_str!("../ui/index.html");

pub fn start_server(port: u16) -> std::io::Result<(u16, thread::JoinHandle<()>)> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    let bound_port = listener.local_addr()?.port();
    let env = Arc::new(Mutex::new(EvalEnv::default()));

    let handle = thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let env_clone = Arc::clone(&env);
            thread::spawn(move || handle_client(stream, env_clone));
        }
    });
    Ok((bound_port, handle))
}

fn handle_client(mut stream: TcpStream, env_arc: Arc<Mutex<EvalEnv>>) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_len = 0usize;

    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let hdr = String::from_utf8_lossy(&buf[..pos]);
                        for line in hdr.lines() {
                            if let Some((k, v)) = line.split_once(':') {
                                if k.eq_ignore_ascii_case("content-length") {
                                    content_len = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                }
                if let Some(hend) = header_end {
                    if buf.len() >= hend + content_len {
                        break;
                    }
                }
                if buf.len() > 256 * 1024 {
                    break;
                }
            }
            Err(_) => return,
        }
    }

    let Some(hend) = header_end else { return };
    let hdr_str = String::from_utf8_lossy(&buf[..hend]);
    let first_line = hdr_str.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let raw_path = parts.next().unwrap_or("/");
    let path = raw_path.split('?').next().unwrap_or("/");
    let body = String::from_utf8_lossy(&buf[hend..buf.len().min(hend + content_len)]).into_owned();

    if method == "GET" && (path == "/" || path == "/index.html") {
        send_response(&mut stream, "200 OK", "text/html; charset=utf-8", INDEX_HTML.as_bytes());
        return;
    }

    if method == "POST" && path.starts_with("/api/") {
        let json = dispatch_api(path, &body, &env_arc);
        send_response(&mut stream, "200 OK", "application/json; charset=utf-8", json.as_bytes());
        return;
    }

    if method == "GET" && path == "/api/formulas" {
        let items: Vec<String> = FORMULAS
            .iter()
            .map(|f| {
                format!(
                    "{{\"subject\":{},\"level\":{},\"title\":{},\"formula\":{}}}",
                    json_str(f.subject),
                    json_str(f.level),
                    json_str(f.title),
                    json_str(f.body)
                )
            })
            .collect();
        let json = format!("{{\"ok\":true,\"items\":[{}]}}", items.join(","));
        send_response(&mut stream, "200 OK", "application/json; charset=utf-8", json.as_bytes());
        return;
    }

    send_response(&mut stream, "404 Not Found", "text/plain; charset=utf-8", b"Not Found");
}

fn send_response(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) {
    let header = format!(
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n",
        status,
        content_type,
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body);
}

fn parse_unit(s: &str) -> AngleUnit {
    match s {
        "RAD" => AngleUnit::Rad,
        "GRAD" => AngleUnit::Grad,
        _ => AngleUnit::Deg,
    }
}

fn dispatch_api(path: &str, body: &str, env_arc: &Arc<Mutex<EvalEnv>>) -> String {
    let t0 = Instant::now();
    let f = parse_form(body);
    let get = |k: &str| f.get(k).map(|s| s.as_str()).unwrap_or("");
    let num = |k: &str| parse_num(get(k));
    let unit = parse_unit(get("angle"));

    match path {
        "/api/eval" => {
            let expr = get("expr");
            let complex_mode = get("complex") == "1";
            let mut env = env_arc.lock().unwrap();
            env.angle_unit = unit;
            env.complex_mode = complex_mode;

            if expr.contains('=') && !expr.contains("==") {
                let x0 = num("x0");
                return match solve_equation(expr, x0, &env) {
                    Ok(x) => {
                        env.vars.insert("X".into(), Complex::real(x));
                        env.vars.insert("Ans".into(), Complex::real(x));
                        let exact = fmt_val(x);
                        let dec = format_decimal(x, 10);
                        format!(
                            "{{\"ok\":true,\"kind\":\"solve\",\"exact\":{},\"decimal\":{},\"us\":{}}}",
                            json_str(&format!("x = {}", exact)),
                            json_str(&format!("x = {}", dec)),
                            t0.elapsed().as_micros()
                        )
                    }
                    Err(e) => err_json(&e),
                };
            }

            match evaluate_expression(expr, &env) {
                Ok(EvalResult::Real { value, exact }) => {
                    if let Some(prev) = env.vars.get("Ans").copied() {
                        env.vars.insert("PreAns".into(), prev);
                    }
                    env.vars.insert("Ans".into(), Complex::real(value));
                    let ex_txt = exact
                        .as_ref()
                        .map(|e| e.display_text())
                        .unwrap_or_else(|| format_decimal(value, 10));
                    let dec_txt = format_decimal(value, 10);
                    let mix_txt = exact.as_ref().and_then(|e| e.mixed_text()).unwrap_or_default();
                    let fact_txt = prime_factorize(value).unwrap_or_default();
                    let dms_txt = to_dms(value).unwrap_or_default();
                    format!(
                        "{{\"ok\":true,\"kind\":\"real\",\"value\":{},\"exact\":{},\"decimal\":{},\"mixed\":{},\"fact\":{},\"dms\":{},\"us\":{}}}",
                        value,
                        json_str(&ex_txt),
                        json_str(&dec_txt),
                        json_str(&mix_txt),
                        json_str(&fact_txt),
                        json_str(&dms_txt),
                        t0.elapsed().as_micros()
                    )
                }
                Ok(EvalResult::Complex(c)) => {
                    env.vars.insert("Ans".into(), c);
                    let rect = format_complex(c, true, false, unit);
                    let polar = format_complex(c, true, true, unit);
                    format!(
                        "{{\"ok\":true,\"kind\":\"complex\",\"exact\":{},\"decimal\":{},\"polar\":{},\"us\":{}}}",
                        json_str(&rect),
                        json_str(&format_complex(c, false, false, unit)),
                        json_str(&polar),
                        t0.elapsed().as_micros()
                    )
                }
                Ok(EvalResult::DivRem { q, r }) => {
                    env.vars.insert("Ans".into(), Complex::real(q as f64));
                    let txt = format!("Q = {} ,  R = {}", q, r);
                    format!(
                        "{{\"ok\":true,\"kind\":\"divr\",\"exact\":{},\"decimal\":{},\"us\":{}}}",
                        json_str(&txt),
                        json_str(&txt),
                        t0.elapsed().as_micros()
                    )
                }
                Err(e) => err_json(&e),
            }
        }
        "/api/var" => {
            let mut env = env_arc.lock().unwrap();
            let op = get("op");
            if op == "set" {
                let name = get("name");
                let val = if f.contains_key("val") {
                    Complex::real(num("val"))
                } else {
                    *env.vars.get("Ans").unwrap_or(&Complex::real(0.0))
                };
                env.vars.insert(name.to_string(), val);
                return format!(
                    "{{\"ok\":true,\"text\":{},\"us\":{}}}",
                    json_str(&format!("Ans → {} ({})", name, fmt_val(val.re))),
                    t0.elapsed().as_micros()
                );
            }
            if op == "reset" {
                *env = EvalEnv::default();
                return format!("{{\"ok\":true,\"us\":{}}}", t0.elapsed().as_micros());
            }
            let names = ["A", "B", "C", "D", "E", "F", "X", "Y", "Z", "M", "Ans"];
            let rows: Vec<(String, String)> = names
                .iter()
                .map(|&n| {
                    let v = env.vars.get(n).map(|c| c.re).unwrap_or(0.0);
                    (n.to_string(), fmt_val(v))
                })
                .collect();
            rows_to_json(&rows, t0.elapsed().as_micros())
        }
        "/api/basen" => {
            let base: u32 = get("base").parse().unwrap_or(10);
            match parse_base_n(get("val"), base) {
                Ok(v) => {
                    let rows = vec![
                        ("DEC (10)".into(), format_base_n(v, 10)),
                        ("HEX (16)".into(), format_base_n(v, 16)),
                        ("OCT (8)".into(), format_base_n(v, 8)),
                        ("BIN (2)".into(), format_base_n(v, 2)),
                    ];
                    rows_to_json(&rows, t0.elapsed().as_micros())
                }
                Err(e) => err_json(&e),
            }
        }
        "/api/eqn" => {
            let rows = match get("tab") {
                "quad" => solve_quadratic(num("a"), num("b"), num("c")),
                "cubic" => solve_cubic(num("a"), num("b"), num("c"), num("d")),
                "sys2" => solve_linear2(num("a1"), num("b1"), num("c1"), num("a2"), num("b2"), num("c2")),
                _ => solve_linear3([
                    [num("m00"), num("m01"), num("m02"), num("m03")],
                    [num("m10"), num("m11"), num("m12"), num("m13")],
                    [num("m20"), num("m21"), num("m22"), num("m23")],
                ]),
            };
            rows_to_json(&rows, t0.elapsed().as_micros())
        }
        "/api/ineq" => {
            let deg: usize = get("deg").parse().unwrap_or(2);
            let op = get("op");
            let cs = if deg == 2 {
                vec![num("a"), num("b"), num("c")]
            } else {
                vec![num("a"), num("b"), num("c"), num("d")]
            };
            let sol = solve_inequality(deg, &cs, op);
            rows_to_json(&[("Tập nghiệm".into(), sol)], t0.elapsed().as_micros())
        }
        "/api/matrix" => {
            let n: usize = get("n").parse().unwrap_or(2).clamp(2, 3);
            let read_m = |p: &str| -> Vec<Vec<f64>> {
                (0..n)
                    .map(|i| (0..n).map(|j| num(&format!("{}_{}_{}", p, i, j))).collect())
                    .collect()
            };
            let a = read_m("a");
            let b = read_m("b");
            let fmt_m = |m: Vec<Vec<f64>>| {
                m.into_iter()
                    .enumerate()
                    .map(|(i, r)| (format!("Hàng {}", i + 1), r.into_iter().map(fmt_val).collect::<Vec<_>>().join("   |   ")))
                    .collect::<Vec<_>>()
            };
            match get("op") {
                "det" => rows_to_json(&[("det(A) =".into(), fmt_val(mat_det(&a)))], t0.elapsed().as_micros()),
                "add" => rows_to_json(&fmt_m(mat_add(&a, &b, 1.0)), t0.elapsed().as_micros()),
                "sub" => rows_to_json(&fmt_m(mat_add(&a, &b, -1.0)), t0.elapsed().as_micros()),
                "mul" => rows_to_json(&fmt_m(mat_mul(&a, &b)), t0.elapsed().as_micros()),
                "tr" => rows_to_json(&fmt_m(mat_transpose(&a)), t0.elapsed().as_micros()),
                "inv" => match mat_inv(&a) {
                    Ok(m) => rows_to_json(&fmt_m(m), t0.elapsed().as_micros()),
                    Err(e) => err_json(&e),
                },
                _ => err_json("Phép toán không hợp lệ"),
            }
        }
        "/api/vector" => {
            let dim: usize = get("dim").parse().unwrap_or(3).clamp(2, 3);
            let u: Vec<f64> = (0..dim).map(|i| num(&format!("u{}", i))).collect();
            let v: Vec<f64> = (0..dim).map(|i| num(&format!("v{}", i))).collect();
            let rows = vector_summary(&u, &v, unit);
            rows_to_json(&rows, t0.elapsed().as_micros())
        }
        "/api/stats" => {
            let raw = get("data");
            let mut entries = Vec::new();
            for item in raw.split(';').filter(|s| !s.trim().is_empty()) {
                if let Some((xs, fs)) = item.split_once(':') {
                    entries.push((parse_num(xs), parse_num(fs).round().max(1.0) as usize));
                } else {
                    entries.push((parse_num(item), 1));
                }
            }
            match compute_stats(&entries) {
                Ok(r) => {
                    let rows = vec![
                        ("Trung bình x̄".into(), fmt_val(r.mean)),
                        ("Cỡ mẫu n ; Σx ; Σx²".into(), format!("{} ; {} ; {}", r.n, format_decimal(r.sum_x, 6), format_decimal(r.sum_x2, 6))),
                        ("Phương sai σ²x ; s²x".into(), format!("{} ; {}", format_decimal(r.var_pop, 6), format_decimal(r.var_samp, 6))),
                        ("Độ lệch chuẩn σx ; sx".into(), format!("{} ; {}", format_decimal(r.sd_pop, 6), format_decimal(r.sd_samp, 6))),
                        ("Q₁ ; Med ; Q₃".into(), format!("{} ; {} ; {}", fmt_val(r.q1), fmt_val(r.med), fmt_val(r.q3))),
                        ("Min ; Max".into(), format!("{} ; {}", fmt_val(r.min), fmt_val(r.max))),
                    ];
                    rows_to_json(&rows, t0.elapsed().as_micros())
                }
                Err(e) => err_json(&e),
            }
        }
        "/api/table" => {
            let fx = get("fx");
            let start = num("start");
            let end = num("end");
            let step = num("step");
            if step <= 0.0 {
                return err_json("Bước nhảy Step phải > 0");
            }
            let base_env = env_arc.lock().unwrap().clone();
            let mut rows = Vec::new();
            for i in 0..60 {
                let x = start + (i as f64) * step;
                if x > end + 1e-9 {
                    break;
                }
                let mut sub = base_env.clone();
                sub.angle_unit = unit;
                sub.complex_mode = false;
                sub.vars.insert("X".into(), Complex::real(x));
                let y = match evaluate_expression(fx, &sub) {
                    Ok(EvalResult::Real { value, exact }) => {
                        exact.map(|e| e.display_text()).unwrap_or_else(|| format_decimal(value, 7))
                    }
                    _ => "ERROR".into(),
                };
                rows.push((format_decimal(x, 7), y));
            }
            rows_to_json(&rows, t0.elapsed().as_micros())
        }
        "/api/tvm" => {
            let res = match get("tab") {
                "simple" => tvm_simple(num("p"), num("r"), num("n")),
                "compound" => {
                    let mode: usize = get("cm").parse().unwrap_or(0);
                    tvm_compound(mode, num("v1"), num("r"), num("n"), num("m").max(1.0), num("v2"))
                }
                _ => tvm_periodic(get("pm") != "save", num("amt"), num("r"), num("n")),
            };
            match res {
                Ok(rows) => rows_to_json(&rows, t0.elapsed().as_micros()),
                Err(e) => err_json(&e),
            }
        }
        "/api/geom" => {
            let res = match (get("tab"), get("sub")) {
                ("dist", "pts") => Ok(geom_dist_points([num("g0"), num("g1"), num("g2")], [num("g3"), num("g4"), num("g5")])),
                ("dist", "pt_line2") => geom_dist_pt_line2([num("g0"), num("g1")], num("g2"), num("g3"), num("g4")),
                ("dist", "pt_plane") => geom_dist_pt_plane3([num("g0"), num("g1"), num("g2")], num("g3"), num("g4"), num("g5"), num("g6")),
                ("dist", "pt_line3") => geom_dist_pt_line3([num("g0"), num("g1"), num("g2")], [num("g3"), num("g4"), num("g5")], [num("g6"), num("g7"), num("g8")]),
                ("angle", s) => geom_angle([num("g0"), num("g1"), num("g2")], [num("g3"), num("g4"), num("g5")], s == "line_plane", unit),
                ("inter", "lines2") | ("rel", "lines2") => geom_rel_lines2(num("g0"), num("g1"), num("g2"), num("g3"), num("g4"), num("g5"), unit),
                ("inter", "line_plane") | ("rel", "line_plane") => geom_rel_line_plane3([num("g0"), num("g1"), num("g2")], [num("g3"), num("g4"), num("g5")], num("g6"), num("g7"), num("g8"), num("g9"), unit),
                ("inter", "plane3") => geom_plane_3pts([num("g0"), num("g1"), num("g2")], [num("g3"), num("g4"), num("g5")], [num("g6"), num("g7"), num("g8")]),
                ("rel", "lines3") => geom_rel_lines3([num("g0"), num("g1"), num("g2")], [num("g3"), num("g4"), num("g5")], [num("g6"), num("g7"), num("g8")], [num("g9"), num("g10"), num("g11")], unit),
                ("rel", "planes") => geom_rel_planes3(num("g0"), num("g1"), num("g2"), num("g3"), num("g4"), num("g5"), num("g6"), num("g7"), unit),
                _ => Err("Chế độ GEOM không hợp lệ".into()),
            };
            match res {
                Ok(rows) => rows_to_json(&rows, t0.elapsed().as_micros()),
                Err(e) => err_json(&e),
            }
        }
        _ => err_json("Unknown API"),
    }
}

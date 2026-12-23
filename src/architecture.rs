//! The README's architecture diagram (#133). Its outside services are drawn from what
//! `.env.example` lists, so a new service can't be missing from it; the rest of the layout is
//! hand-placed. A test, so a stale diagram fails CI. Rebuild:
//! `UPDATE_DIAGRAMS=1 cargo nextest run architecture`.

use std::fmt::Write as _;

/// An outside service, shown when `.env.example` lists any of its variables.
struct Service {
    name: &'static str,
    tag: &'static str,
    lines: [&'static str; 2],
    /// Label on its arrow.
    via: &'static str,
    /// Calls into src/app (drawn on the left) rather than being called by src/features (right).
    inbound: bool,
    vars: &'static [&'static str],
}

const SERVICES: &[Service] = &[
    Service {
        name: "Neon Postgres",
        tag: "DB",
        lines: ["sqlx · migrations/", "what users change"],
        via: "SQLX",
        inbound: false,
        vars: &["DATABASE_URL"],
    },
    Service {
        name: "Resend",
        tag: "EMAIL",
        lines: ["verify, reset and", "invite links"],
        via: "HTTPS",
        inbound: false,
        vars: &["RESEND_API_KEY", "EMAIL_FROM"],
    },
    Service {
        name: "Gemini",
        tag: "LLM",
        lines: ["reads Inbound Calls", "OpenAI-compatible"],
        via: "HTTPS",
        inbound: false,
        vars: &["LLM_API_KEY", "LLM_BASE_URL", "LLM_MODEL"],
    },
    Service {
        name: "Slack or Discord",
        tag: "CHAT",
        lines: ["a line for each", "processed Call"],
        via: "HTTPS",
        inbound: false,
        vars: &["CHAT_WEBHOOK_URL"],
    },
    Service {
        name: "Voice agent",
        tag: "INTAKE",
        lines: ["posts Inbound Calls", "HMAC-signed"],
        via: "WEBHOOK",
        inbound: true,
        vars: &["INTAKE_SECRET", "INTAKE_WORKSPACE_ID"],
    },
];

/// Variables that configure CRMS itself rather than name an outside service.
const NOT_SERVICES: &[&str] = &[
    "HOST",
    "PORT",
    "CLIENT_IP_HEADER",
    "PUBLIC_URL",
    "RENDER_EXTERNAL_URL",
    "CRON_SECRET",
    "UPDATE_DIAGRAMS",
];

const WIDTH: i32 = 960;
const BOX_H: i32 = 80;
const EASE_IN_OUT: &str = "cubic-bezier(0.65, 0, 0.35, 1)"; // ease-power2-in-out, styles.css
const EASE_OUT: &str = "cubic-bezier(0.25, 1, 0.5, 1)"; // ease-power3-out
const SANS: &str = "'Geist', ui-sans-serif, system-ui, sans-serif";
const MONO: &str = "'Geist Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace";

/// Each `NAME=` line of `.env.example`, commented out or not.
fn env_vars(example: &str) -> Vec<&str> {
    example
        .lines()
        .filter_map(|l| {
            let name = l.trim_start_matches('#').trim_start().split_once('=')?.0;
            let ok = !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
            ok.then_some(name)
        })
        .collect()
}

struct Theme {
    id: &'static str,
    scheme: &'static str,
    paper: &'static str,
    ink: &'static str,
    /// `ink` as r,g,b, for translucent fills and strokes.
    rgb: &'static str,
    muted: &'static str,
    accent: &'static str,
    accent_rgb: &'static str,
    link: &'static str,
}

const LIGHT: Theme = Theme {
    id: "architecture",
    scheme: "light",
    paper: "#ffffff",
    ink: "#16181d",
    rgb: "22,24,29",
    muted: "#66666d",
    accent: "#4124fb",
    accent_rgb: "65,36,251",
    link: "#0f766e",
};

const DARK: Theme = Theme {
    id: "architecture-dark",
    scheme: "dark",
    paper: "#161616",
    ink: "#f9fbff",
    rgb: "249,251,255",
    muted: "#878787",
    accent: "#7b6aff",
    accent_rgb: "123,106,255",
    link: "#2dd4bf",
};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

enum Kind {
    App,
    Core,
    Client,
    External,
}

#[expect(
    clippy::too_many_arguments,
    reason = "one call per box, each argument a different field"
)]
fn node(
    s: &mut String,
    th: &Theme,
    kind: &Kind,
    x: i32,
    y: i32,
    w: i32,
    tag: &str,
    name: &str,
    lines: [&str; 2],
) {
    let (fill, stroke) = match kind {
        Kind::App => (th.paper.to_owned(), th.ink.to_owned()),
        Kind::Core => (format!("rgba({},0.1)", th.accent_rgb), th.accent.to_owned()),
        Kind::Client => (format!("rgba({},0.08)", th.rgb), th.muted.to_owned()),
        Kind::External => (
            format!("rgba({},0.03)", th.rgb),
            format!("rgba({},0.3)", th.rgb),
        ),
    };
    let cx = x + w / 2;
    let tw = tag.len() as i32 * 6 + 10;
    let _ = writeln!(
        s,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{BOX_H}" rx="6" fill="{paper}"/>
<rect x="{x}" y="{y}" width="{w}" height="{BOX_H}" rx="6" fill="{fill}" stroke="{stroke}"/>
<rect x="{tx}" y="{ty}" width="{tw}" height="12" rx="2" fill="none" stroke="rgba({rgb},0.25)" stroke-width="0.8"/>
<text x="{tcx}" y="{tty}" fill="{muted}" font-size="7" font-family="{MONO}" text-anchor="middle" letter-spacing="0.08em">{tag}</text>
<text x="{cx}" y="{ny}" fill="{ink}" font-size="12" font-weight="600" font-family="{SANS}" text-anchor="middle">{name}</text>
<text x="{cx}" y="{l1}" fill="{muted}" font-size="9" font-family="{MONO}" text-anchor="middle">{a}</text>
<text x="{cx}" y="{l2}" fill="{muted}" font-size="9" font-family="{MONO}" text-anchor="middle">{b}</text>"#,
        paper = th.paper,
        rgb = th.rgb,
        muted = th.muted,
        ink = th.ink,
        tx = x + 8,
        ty = y + 6,
        tcx = x + 8 + tw / 2,
        tty = y + 15,
        ny = y + 38,
        l1 = y + 54,
        l2 = y + 68,
        tag = esc(tag),
        name = esc(name),
        a = esc(lines[0]),
        b = esc(lines[1]),
    );
}

/// An arrow along `d`, with a label at (lx, ly), and a dot that travels it once after `delay` ms.
#[expect(
    clippy::too_many_arguments,
    reason = "one call per arrow, each argument a different field"
)]
fn arrow(
    s: &mut String,
    th: &Theme,
    d: &str,
    link: bool,
    label: &str,
    lx: i32,
    ly: i32,
    delay: i32,
) {
    let (color, marker) = if link {
        (th.link, "link")
    } else {
        (th.muted, "arrow")
    };
    let id = th.id;
    let lw = label.len() as i32 * 6 + 8;
    let _ = writeln!(
        s,
        r#"<path d="{d}" fill="none" stroke="{color}" stroke-width="1.2" marker-end="url(#{id}-{marker})"/>
<path class="dot" style="animation-delay: {delay}ms" d="{d}" pathLength="1" fill="none" stroke="{color}" stroke-width="6" stroke-linecap="round"/>
<rect x="{rx}" y="{ry}" width="{lw}" height="12" rx="2" fill="{paper}"/>
<text x="{lx}" y="{ty}" fill="{color}" font-size="8" font-family="{MONO}" text-anchor="middle" letter-spacing="0.06em">{label}</text>"#,
        paper = th.paper,
        rx = lx - lw / 2,
        ry = ly - 9,
        ty = ly,
        label = esc(label),
    );
}

fn svg(services: &[&Service], th: &Theme) -> String {
    let id = th.id;
    let (inbound, outbound): (Vec<&Service>, Vec<&Service>) =
        services.iter().partition(|s| s.inbound);
    // Left column: Browser, UptimeRobot, then inbound services; right: outbound, level with src/features.
    let left_y = |i: usize| 236 + 128 * i as i32;
    let right_y = |i: usize| 380 + 112 * i as i32;
    let bottom = [
        484,
        left_y(1 + inbound.len()) - 128 + BOX_H,
        right_y(outbound.len().max(1)) - 112 + BOX_H,
    ]
    .into_iter()
    .max()
    .unwrap_or(484);
    let legend = bottom + 40;
    let height = legend + 52;
    let names = services
        .iter()
        .map(|s| s.name)
        .collect::<Vec<_>>()
        .join(", ");

    let mut s = String::new();
    let _ = write!(
        s,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by src/architecture.rs from .env.example; do not edit. Rebuild: UPDATE_DIAGRAMS=1 cargo nextest run architecture -->
<svg viewBox="0 0 {WIDTH} {height}" xmlns="http://www.w3.org/2000/svg" role="img" aria-labelledby="{id}-title {id}-desc" id="{id}-root">
<title id="{id}-title">CRMS architecture</title>
<desc id="{id}-desc">The browser and UptimeRobot call src/app in the crms binary on Vercel; src/app calls src/features, which holds the data and rules. Outside services: {names}. GitHub Actions checks each change and Vercel deploys main.</desc>
<style>
#{id}-root {{ color-scheme: {scheme}; }}
#{id}-root .dot {{ stroke-dasharray: 0 2; opacity: 0; animation: {id}-travel 900ms {EASE_IN_OUT}; }}
#{id}-root .zone {{ animation: {id}-in 400ms {EASE_OUT} backwards; }}
@keyframes {id}-travel {{ 0% {{ stroke-dashoffset: 0; opacity: 1; }} 90% {{ opacity: 1; }} 100% {{ stroke-dashoffset: -1; opacity: 0; }} }}
@keyframes {id}-in {{ from {{ opacity: 0; }} }}
@media (prefers-reduced-motion: reduce) {{ #{id}-root * {{ animation: none !important; }} }}
</style>
<defs>
<marker id="{id}-arrow" markerWidth="8" markerHeight="6" refX="7" refY="3" orient="auto"><polygon points="0 0, 8 3, 0 6" fill="{muted}"/></marker>
<marker id="{id}-link" markerWidth="8" markerHeight="6" refX="7" refY="3" orient="auto"><polygon points="0 0, 8 3, 0 6" fill="{link}"/></marker>
</defs>
<rect width="100%" height="100%" fill="{paper}"/>
<g class="zone">
<rect x="272" y="184" width="384" height="300" rx="8" fill="rgba({rgb},0.02)" stroke="rgba({rgb},0.1)" stroke-width="0.8"/>
<rect x="280" y="188" width="104" height="12" rx="2" fill="{paper}"/>
<text x="284" y="197" fill="{muted}" font-size="7" font-family="{MONO}" letter-spacing="0.14em">VERCEL · DOCKER</text>
</g>
"#,
        scheme = th.scheme,
        paper = th.paper,
        muted = th.muted,
        link = th.link,
        rgb = th.rgb,
    );

    // Arrows first, so boxes sit on top. The request path plays first, then the outside services.
    arrow(
        &mut s,
        th,
        "M536,136 V184",
        false,
        "AUTO-DEPLOY",
        584,
        163,
        0,
    );
    arrow(&mut s, th, "M200,276 H296", true, "HTTPS", 236, 260, 0);
    for (i, svc) in std::iter::once(None)
        .chain(inbound.iter().map(Some))
        .enumerate()
    {
        let y = left_y(i + 1) + BOX_H / 2;
        let d = format!("M200,{y} H248 V300 H296");
        let (label, link) = svc.map_or(("/HEALTHZ", true), |s| (s.via, true));
        arrow(&mut s, th, &d, link, label, 228, y - 8, 200 * i as i32);
    }
    arrow(&mut s, th, "M464,316 V380", false, "CALLS", 490, 351, 700);
    for (i, svc) in outbound.iter().enumerate() {
        let y = right_y(i) + BOX_H / 2;
        let d = if i == 0 {
            format!("M632,{y} H720")
        } else {
            format!("M632,420 H676 V{y} H720")
        };
        arrow(
            &mut s,
            th,
            &d,
            i > 0,
            svc.via,
            698,
            y - 8,
            1400 + 300 * i as i32,
        );
    }

    node(
        &mut s,
        th,
        &Kind::External,
        416,
        40,
        240,
        "CI",
        "GitHub Actions",
        [
            "fmt · clippy · nextest · audit",
            "merge to main → auto-deploy",
        ],
    );
    node(
        &mut s,
        th,
        &Kind::Client,
        40,
        left_y(0),
        160,
        "CLIENT",
        "Browser",
        ["server-rendered pages", "+ small TS runtime"],
    );
    node(
        &mut s,
        th,
        &Kind::External,
        40,
        left_y(1),
        160,
        "MONITOR",
        "UptimeRobot",
        ["pings /healthz", "every 5 minutes"],
    );
    for (i, svc) in inbound.iter().enumerate() {
        node(
            &mut s,
            th,
            &Kind::External,
            40,
            left_y(i + 2),
            160,
            svc.tag,
            svc.name,
            svc.lines,
        );
    }
    node(
        &mut s,
        th,
        &Kind::App,
        296,
        236,
        336,
        "APP",
        "src/app",
        [
            "pages + routes · /healthz",
            "/api/v1 JSON, /mcp · bearer tokens",
        ],
    );
    node(
        &mut s,
        th,
        &Kind::Core,
        296,
        380,
        336,
        "CORE",
        "src/features",
        ["data + rules", "never imports src/app"],
    );
    for (i, svc) in outbound.iter().enumerate() {
        node(
            &mut s,
            th,
            &Kind::External,
            720,
            right_y(i),
            200,
            svc.tag,
            svc.name,
            svc.lines,
        );
    }

    let _ = write!(
        s,
        r#"<line x1="40" y1="{legend}" x2="920" y2="{legend}" stroke="rgba({rgb},0.1)" stroke-width="0.8"/>
<text x="40" y="{t}" fill="{muted}" font-size="8" font-family="{MONO}" letter-spacing="0.18em">LEGEND · OUTSIDE SERVICES COME FROM .ENV.EXAMPLE</text>
<rect x="40" y="{r}" width="14" height="10" rx="2" fill="rgba({arg},0.1)" stroke="{accent}"/>
<text x="60" y="{l}" fill="{muted}" font-size="9" font-family="{SANS}">Focal: data + rules</text>
<rect x="188" y="{r}" width="14" height="10" rx="2" fill="{paper}" stroke="{ink}"/>
<text x="208" y="{l}" fill="{muted}" font-size="9" font-family="{SANS}">Application</text>
<rect x="296" y="{r}" width="14" height="10" rx="2" fill="rgba({rgb},0.08)" stroke="{muted}"/>
<text x="316" y="{l}" fill="{muted}" font-size="9" font-family="{SANS}">Client</text>
<rect x="380" y="{r}" width="14" height="10" rx="2" fill="rgba({rgb},0.03)" stroke="rgba({rgb},0.3)"/>
<text x="400" y="{l}" fill="{muted}" font-size="9" font-family="{SANS}">Outside service</text>
<line x1="516" y1="{a}" x2="544" y2="{a}" stroke="{link}" stroke-width="1.2" marker-end="url(#{id}-link)"/>
<text x="552" y="{l}" fill="{muted}" font-size="9" font-family="{SANS}">HTTP call</text>
<line x1="636" y1="{a}" x2="664" y2="{a}" stroke="{muted}" stroke-width="1.2" marker-end="url(#{id}-arrow)"/>
<text x="672" y="{l}" fill="{muted}" font-size="9" font-family="{SANS}">Internal call or deploy</text>
</svg>
"#,
        t = legend + 16,
        r = legend + 24,
        l = legend + 32,
        a = legend + 28,
        rgb = th.rgb,
        arg = th.accent_rgb,
        accent = th.accent,
        paper = th.paper,
        ink = th.ink,
        muted = th.muted,
        link = th.link,
    );
    s
}

#[test]
fn architecture_shows_every_service_in_env_example() {
    let root = env!("CARGO_MANIFEST_DIR");
    let example = std::fs::read_to_string(format!("{root}/.env.example")).unwrap();
    let vars = env_vars(&example);
    assert!(vars.contains(&"DATABASE_URL"), "parsed .env.example");
    for var in &vars {
        assert!(
            NOT_SERVICES.contains(var) || SERVICES.iter().any(|s| s.vars.contains(var)),
            ".env.example lists {var}, which the architecture diagram doesn't know. Add its \
             service to SERVICES (or the variable to NOT_SERVICES) in src/architecture.rs, then \
             rebuild with `UPDATE_DIAGRAMS=1 cargo nextest run architecture`."
        );
    }
    let services: Vec<&Service> = SERVICES
        .iter()
        .filter(|s| s.vars.iter().any(|v| vars.contains(v)))
        .collect();
    for (th, file) in [
        (&LIGHT, "architecture.svg"),
        (&DARK, "architecture-dark.svg"),
    ] {
        let path = format!("{root}/docs/media/{file}");
        let fresh = svg(&services, th);
        if std::env::var_os("UPDATE_DIAGRAMS").is_some() {
            std::fs::write(&path, &fresh).unwrap();
        } else {
            let committed = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                committed == fresh,
                "docs/media/{file} is stale: .env.example or src/architecture.rs changed. \
                 Rebuild with `UPDATE_DIAGRAMS=1 cargo nextest run architecture` and commit the SVGs."
            );
        }
    }
}

#[test]
fn reads_commented_and_set_variables_only() {
    let vars =
        env_vars("# Required. Postgres where=1\nDATABASE_URL=x\n# PORT=3000\n#   cp a b && c=d\n");
    assert_eq!(vars, ["DATABASE_URL", "PORT"]);
}

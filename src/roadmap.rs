//! The README's roadmap (#134). Milestone names, order and sections come from
//! docs/implementation-plan.md; progress comes from GitHub Milestones, saved by
//! .github/workflows/roadmap.yml into docs/media/roadmap-milestones.json. A test, so a stale
//! roadmap fails CI. Rebuild: refresh the JSON (the workflow's "Fetch Milestones" step), then
//! `UPDATE_DIAGRAMS=1 cargo nextest run roadmap`.

use std::fmt::Write as _;

/// Shipped before GitHub Milestones were used, so they have none.
const SHIPPED_BEFORE_MILESTONES: &[&str] = &[
    "M0", "M1", "M2", "M3", "M4", "M5", "M6", "M7", "M8", "M14", "M15", "M16", "M17", "M18",
];

const WIDTH: i32 = 960;
const COL_W: i32 = 420;
const ROW_H: i32 = 26;
const HEAD_H: i32 = 34;
const TOP: i32 = 84;
const BAR_W: i32 = 80;
const EASE_OUT: &str = "cubic-bezier(0.25, 1, 0.5, 1)"; // ease-power3-out, styles.css
const EASE_IN_OUT: &str = "cubic-bezier(0.65, 0, 0.35, 1)"; // ease-power2-in-out
const SANS: &str = "'Geist', ui-sans-serif, system-ui, sans-serif";
const MONO: &str = "'Geist Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace";

/// A `### Mn — Title` heading of the plan, under the `## Section` it sits in.
struct Milestone {
    id: String,
    title: String,
    section: String,
    /// Its section says it is paused (the Mobile milestones).
    deferred: bool,
}

fn plan_milestones(plan: &str) -> Vec<Milestone> {
    let mut out = Vec::new();
    let (mut section, mut deferred) = (String::new(), false);
    for line in plan.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            section = h.split(" (").next().unwrap_or(h).to_owned();
            deferred = false;
        } else if line.starts_with("Paused until") {
            deferred = true;
        } else if let Some((id, title)) =
            line.strip_prefix("### ").and_then(|h| h.split_once(" — "))
            && id.starts_with('M')
            && id[1..].bytes().all(|b| b.is_ascii_digit())
        {
            out.push(Milestone {
                id: id.to_owned(),
                title: title.to_owned(),
                section: section.clone(),
                deferred,
            });
        }
    }
    out
}

/// One GitHub Milestone, as the workflow saves it.
#[derive(serde::Deserialize)]
struct Github {
    title: String,
    state: String,
    open_issues: u32,
    closed_issues: u32,
}

#[derive(Debug, PartialEq, Eq)]
enum Status {
    Done,
    /// n of m issues closed.
    InProgress(u32, u32),
    NotStarted,
    Paused,
    /// In the plan with no GitHub Milestone.
    Missing,
}

fn status(m: &Milestone, github: &[Github]) -> Status {
    if m.deferred {
        return Status::Paused;
    }
    let prefix = format!("{} — ", m.id);
    let Some(g) = github.iter().find(|g| g.title.starts_with(&prefix)) else {
        return if SHIPPED_BEFORE_MILESTONES.contains(&m.id.as_str()) {
            Status::Done
        } else {
            Status::Missing
        };
    };
    let total = g.open_issues + g.closed_issues;
    if g.state == "closed" || (g.open_issues == 0 && g.closed_issues > 0) {
        Status::Done
    } else if g.closed_issues > 0 {
        Status::InProgress(g.closed_issues, total)
    } else {
        Status::NotStarted
    }
}

struct Theme {
    id: &'static str,
    scheme: &'static str,
    paper: &'static str,
    ink: &'static str,
    rgb: &'static str,
    muted: &'static str,
    accent: &'static str,
    done: &'static str,
}

const LIGHT: Theme = Theme {
    id: "roadmap",
    scheme: "light",
    paper: "#ffffff",
    ink: "#16181d",
    rgb: "22,24,29",
    muted: "#66666d",
    accent: "#4124fb",
    done: "#0f766e",
};

const DARK: Theme = Theme {
    id: "roadmap-dark",
    scheme: "dark",
    paper: "#161616",
    ink: "#f9fbff",
    rgb: "249,251,255",
    muted: "#878787",
    accent: "#7b6aff",
    done: "#2dd4bf",
};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn svg(rows: &[(Milestone, Status)], th: &Theme) -> String {
    let id = th.id;
    // The next milestone: the first in plan order that is neither done nor paused.
    let next = rows
        .iter()
        .position(|(_, s)| !matches!(s, Status::Done | Status::Paused));
    // Sections fill the left column, then the right, splitting where the rows come out most even.
    let mut sections: Vec<(&str, Vec<usize>)> = Vec::new();
    for (i, (m, _)) in rows.iter().enumerate() {
        match sections.last_mut() {
            Some((name, list)) if *name == m.section => list.push(i),
            _ => sections.push((&m.section, vec![i])),
        }
    }
    let height_of = |s: &[(&str, Vec<usize>)]| {
        s.iter()
            .map(|(_, l)| HEAD_H + ROW_H * l.len() as i32)
            .sum::<i32>()
    };
    let split = (0..=sections.len())
        .min_by_key(|&k| height_of(&sections[..k]).max(height_of(&sections[k..])))
        .unwrap_or(0);
    let body = height_of(&sections[..split]).max(height_of(&sections[split..]));
    let legend = TOP + body + 12;
    let height = legend + 40;
    let done = rows.iter().filter(|(_, s)| *s == Status::Done).count();
    let next_text = next.map_or("nothing".to_owned(), |i| {
        format!("{} {}", rows[i].0.id, rows[i].0.title)
    });

    let mut s = String::new();
    let _ = write!(
        s,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by src/roadmap.rs from docs/implementation-plan.md and GitHub Milestones; do not edit. Rebuild: UPDATE_DIAGRAMS=1 cargo nextest run roadmap -->
<svg viewBox="0 0 {WIDTH} {height}" xmlns="http://www.w3.org/2000/svg" role="img" aria-labelledby="{id}-title {id}-desc" id="{id}-root">
<title id="{id}-title">CRMS roadmap</title>
<desc id="{id}-desc">Milestones in build order from the implementation plan: {done} of {total} done. Next: {next_text}. The Mobile milestones are paused until billing ships.</desc>
<style>
#{id}-root {{ color-scheme: {scheme}; }}
#{id}-root .fill {{ transform-box: fill-box; transform-origin: left center; animation: {id}-fill 900ms {EASE_OUT} backwards; }}
#{id}-root .next {{ transform-box: fill-box; transform-origin: center; animation: {id}-pulse 1400ms {EASE_IN_OUT} 1200ms 3; }}
@keyframes {id}-fill {{ from {{ transform: scaleX(0); }} }}
@keyframes {id}-pulse {{ 50% {{ opacity: 0.25; transform: scale(1.8); }} }}
@media (prefers-reduced-motion: reduce) {{ #{id}-root * {{ animation: none !important; }} }}
</style>
<rect width="100%" height="100%" fill="{paper}"/>
<text x="40" y="44" fill="{muted}" font-size="8" font-family="{MONO}" letter-spacing="0.18em">ROADMAP · FROM THE PLAN AND GITHUB MILESTONES</text>
<text x="40" y="64" fill="{ink}" font-size="15" font-weight="600" font-family="{SANS}">{done} of {total} milestones done · next: {next_esc}</text>
"#,
        total = rows.len(),
        next_text = esc(&next_text),
        next_esc = esc(&next_text),
        scheme = th.scheme,
        paper = th.paper,
        muted = th.muted,
        ink = th.ink,
    );

    for (col, list) in [&sections[..split], &sections[split..]]
        .into_iter()
        .enumerate()
    {
        let x = 40 + col as i32 * (COL_W + 40);
        let mut y = TOP;
        for (name, idx) in list {
            let _ = writeln!(
                s,
                r#"<text x="{x}" y="{ty}" fill="{muted}" font-size="8" font-family="{MONO}" letter-spacing="0.18em">{name}</text>
<line x1="{x}" y1="{ly}" x2="{x2}" y2="{ly}" stroke="rgba({rgb},0.1)" stroke-width="0.8"/>"#,
                ty = y + 20,
                ly = y + 27,
                x2 = x + COL_W,
                name = esc(&name.to_uppercase()),
                muted = th.muted,
                rgb = th.rgb,
            );
            y += HEAD_H;
            for &i in idx {
                let (m, st) = &rows[i];
                let (share, label, color) = match st {
                    Status::Done => (1.0, "Done".to_owned(), th.done),
                    Status::InProgress(n, of) => (
                        f64::from(*n) / f64::from(*of),
                        format!("{n} of {of}"),
                        th.accent,
                    ),
                    Status::NotStarted => (0.0, "Not started".to_owned(), th.muted),
                    Status::Paused => (0.0, "Paused".to_owned(), th.muted),
                    Status::Missing => (0.0, "No Milestone".to_owned(), th.muted),
                };
                let ty = y + 17;
                let bx = x + COL_W - BAR_W - 76;
                let ink = if *st == Status::Paused {
                    th.muted
                } else {
                    th.ink
                };
                let _ = writeln!(
                    s,
                    r#"<text x="{x}" y="{ty}" fill="{muted}" font-size="10" font-family="{MONO}">{mid}</text>
<text x="{tx}" y="{ty}" fill="{ink}" font-size="12" font-family="{SANS}">{title}</text>
<rect x="{bx}" y="{by}" width="{BAR_W}" height="4" rx="2" fill="rgba({rgb},0.1)"/>"#,
                    tx = x + 40,
                    by = y + 11,
                    mid = esc(&m.id),
                    title = esc(&m.title),
                    muted = th.muted,
                    rgb = th.rgb,
                );
                let w = (f64::from(BAR_W) * share).round() as i32;
                if w > 0 {
                    let _ = writeln!(
                        s,
                        r#"<rect class="fill" style="animation-delay: {delay}ms" x="{bx}" y="{by}" width="{w}" height="4" rx="2" fill="{color}"/>"#,
                        delay = 30 * i,
                        by = y + 11,
                    );
                }
                if Some(i) == next {
                    let _ = writeln!(
                        s,
                        r#"<circle cx="{cx}" cy="{cy}" r="3" fill="{accent}" opacity="0.35"/>
<circle class="next" cx="{cx}" cy="{cy}" r="3" fill="{accent}"/>"#,
                        cx = bx - 12,
                        cy = y + 13,
                        accent = th.accent,
                    );
                }
                let _ = writeln!(
                    s,
                    r#"<text x="{lx}" y="{ty}" fill="{color}" font-size="10" font-family="{MONO}" text-anchor="end">{label}</text>"#,
                    lx = x + COL_W,
                );
                y += ROW_H;
            }
        }
    }

    let _ = write!(
        s,
        r#"<line x1="40" y1="{legend}" x2="920" y2="{legend}" stroke="rgba({rgb},0.1)" stroke-width="0.8"/>
<text x="40" y="{t}" fill="{muted}" font-size="9" font-family="{SANS}">Bars fill with each GitHub Milestone's closed issues; the dot marks the next milestone. M0–M18 shipped before Milestones were used.</text>
</svg>
"#,
        t = legend + 22,
        rgb = th.rgb,
        muted = th.muted,
    );
    s
}

fn load() -> (Vec<Milestone>, Vec<Github>) {
    let root = env!("CARGO_MANIFEST_DIR");
    let plan = std::fs::read_to_string(format!("{root}/docs/implementation-plan.md")).unwrap();
    let json =
        std::fs::read_to_string(format!("{root}/docs/media/roadmap-milestones.json")).unwrap();
    (plan_milestones(&plan), serde_json::from_str(&json).unwrap())
}

/// CI runs this on the committed JSON; the roadmap workflow runs it on a fresh fetch, so a PR
/// that adds a plan milestone without a GitHub Milestone fails.
#[test]
fn every_plan_milestone_has_a_github_milestone() {
    let (plan, github) = load();
    assert!(plan.iter().any(|m| m.id == "M19"), "parsed the plan");
    let missing: Vec<&str> = plan
        .iter()
        .filter(|m| status(m, &github) == Status::Missing)
        .map(|m| m.id.as_str())
        .collect();
    assert!(
        missing.is_empty(),
        "docs/implementation-plan.md has milestones with no GitHub Milestone: {missing:?}. \
         Create one titled \"<id> — <title>\" (gh api repos/jkingz/crms/milestones -f title=...)."
    );
}

#[test]
fn roadmap_matches_the_plan_and_milestones() {
    let root = env!("CARGO_MANIFEST_DIR");
    let (plan, github) = load();
    let rows: Vec<(Milestone, Status)> = plan
        .into_iter()
        .map(|m| {
            let st = status(&m, &github);
            (m, st)
        })
        .collect();
    for (th, file) in [(&LIGHT, "roadmap.svg"), (&DARK, "roadmap-dark.svg")] {
        let path = format!("{root}/docs/media/{file}");
        let fresh = svg(&rows, th);
        if std::env::var_os("UPDATE_DIAGRAMS").is_some() {
            std::fs::write(&path, &fresh).unwrap();
        } else {
            let committed = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                committed == fresh,
                "docs/media/{file} is stale: the plan, the Milestones JSON or src/roadmap.rs \
                 changed. Rebuild with `UPDATE_DIAGRAMS=1 cargo nextest run roadmap` and commit the SVGs."
            );
        }
    }
}

#[test]
fn statuses_follow_issue_counts_and_paused_sections() {
    let plan = plan_milestones(
        "## SaaS\n\n### M19 — A\n### M20 — B\n### M21 — C\n### M22 — D\n### Later\n\n## Mobile (Exact)\n\nPaused until billing ships.\n\n### S0 — Spike\n### M9 — API\n",
    );
    let ids: Vec<_> = plan
        .iter()
        .map(|m| (m.id.as_str(), m.section.as_str(), m.deferred))
        .collect();
    assert_eq!(
        ids,
        [
            ("M19", "SaaS", false),
            ("M20", "SaaS", false),
            ("M21", "SaaS", false),
            ("M22", "SaaS", false),
            ("M9", "Mobile", true)
        ]
    );
    let g = |title: &str, state: &str, open, closed| Github {
        title: title.to_owned(),
        state: state.to_owned(),
        open_issues: open,
        closed_issues: closed,
    };
    let github = [
        g("M19 — A", "open", 0, 11),
        g("M20 — B", "open", 2, 4),
        g("M21 — C", "open", 0, 0),
    ];
    let got: Vec<_> = plan.iter().map(|m| status(m, &github)).collect();
    assert_eq!(
        got,
        [
            Status::Done,
            Status::InProgress(4, 6),
            Status::NotStarted,
            Status::Missing,
            Status::Paused
        ]
    );
}

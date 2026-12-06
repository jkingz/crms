//! The README's entity-relationship diagram, drawn from the migrated test database (#132).
//! A test, so a migration without a rebuilt ERD fails CI. Rebuild:
//! `UPDATE_DIAGRAMS=1 cargo nextest run erd`.

use std::fmt::Write as _;

use sqlx::PgPool;

struct Column {
    name: String,
    ty: String,
    pk: bool,
}

struct Table {
    name: String,
    columns: Vec<Column>,
}

/// (table, column) references (table, column).
type ForeignKey = (String, String, String, String);

const WIDTH: i32 = 960;
const MARGIN: i32 = 40;
const GAP: i32 = 64;
const COLS: i32 = 3;
const HEADER: i32 = 34;
const ROW: i32 = 22;
const EASE_OUT: &str = "cubic-bezier(0.25, 1, 0.5, 1)"; // ease-power3-out, styles.css
const EASE_IN_OUT: &str = "cubic-bezier(0.65, 0, 0.35, 1)"; // ease-power2-in-out
const SANS: &str = "'Geist', ui-sans-serif, system-ui, sans-serif";
const MONO: &str = "'Geist Mono', ui-monospace, 'SF Mono', Menlo, Consolas, monospace";

async fn read(db: &PgPool) -> sqlx::Result<(Vec<Table>, Vec<ForeignKey>)> {
    let rows: Vec<(String, String, String, bool)> = sqlx::query_as(
        "select c.relname::text, a.attname::text, format_type(a.atttypid, a.atttypmod),
                exists (select 1 from pg_constraint p
                        where p.conrelid = c.oid and p.contype = 'p' and a.attnum = any (p.conkey))
         from pg_class c
         join pg_namespace n on n.oid = c.relnamespace
         join pg_attribute a on a.attrelid = c.oid
         where n.nspname = 'public' and c.relkind = 'r' and c.relname <> '_sqlx_migrations'
           and a.attnum > 0 and not a.attisdropped
         order by c.relname, a.attnum",
    )
    .fetch_all(db)
    .await?;
    let mut tables: Vec<Table> = Vec::new();
    for (table, name, ty, pk) in rows {
        if tables.last().is_none_or(|t| t.name != table) {
            tables.push(Table {
                name: table,
                columns: Vec::new(),
            });
        }
        if let Some(t) = tables.last_mut() {
            // Postgres's own short names, so long types fit the box.
            let ty = ty
                .replace("timestamp with time zone", "timestamptz")
                .replace("timestamp without time zone", "timestamp")
                .replace("character varying", "varchar");
            t.columns.push(Column { name, ty, pk });
        }
    }
    let fks = sqlx::query_as(
        "select c.relname::text, a.attname::text, fc.relname::text, fa.attname::text
         from pg_constraint p
         join pg_class c on c.oid = p.conrelid
         join pg_namespace n on n.oid = c.relnamespace
         join pg_class fc on fc.oid = p.confrelid
         cross join lateral unnest(p.conkey, p.confkey) as k (col, fcol)
         join pg_attribute a on a.attrelid = c.oid and a.attnum = k.col
         join pg_attribute fa on fa.attrelid = fc.oid and fa.attnum = k.fcol
         where p.contype = 'f' and n.nspname = 'public'
         order by 1, 2, 3, 4",
    )
    .fetch_all(db)
    .await?;
    Ok((tables, fks))
}

struct Theme {
    id: &'static str,
    scheme: &'static str,
    paper: &'static str,
    ink: &'static str,
    muted: &'static str,
    accent: &'static str,
    header: &'static str,
    border: &'static str,
}

const LIGHT: Theme = Theme {
    id: "erd",
    scheme: "light",
    paper: "#ffffff",
    ink: "#16181d",
    muted: "#66666d",
    accent: "#4124fb",
    header: "#f4f4f5",
    border: "#d4d4d8",
};

const DARK: Theme = Theme {
    id: "erd-dark",
    scheme: "dark",
    paper: "#161616",
    ink: "#f9fbff",
    muted: "#878787",
    accent: "#7b6aff",
    header: "#222222",
    border: "#3a3a3a",
};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Tables go into columns, each into the shortest so far (masonry), in name order.
fn svg(tables: &[Table], fks: &[ForeignKey], th: &Theme) -> String {
    let w = (WIDTH - 2 * MARGIN - (COLS - 1) * GAP) / COLS;
    let mut heights = [MARGIN + 30; COLS as usize];
    let mut boxes = Vec::new(); // (x, y) per table
    for t in tables {
        let (col, y) = heights
            .iter()
            .copied()
            .enumerate()
            .min_by_key(|&(i, h)| (h, i))
            .unwrap_or((0, MARGIN));
        let x = MARGIN + col as i32 * (w + GAP);
        boxes.push((x, y));
        heights[col] = y + HEADER + ROW * t.columns.len() as i32 + 8 + GAP / 2;
    }
    let height = heights.iter().copied().max().unwrap_or(MARGIN) - GAP / 2 + MARGIN;
    let row_y = |table: &str, column: &str| {
        let i = tables.iter().position(|t| t.name == table)?;
        let r = tables[i].columns.iter().position(|c| c.name == column)?;
        Some((boxes[i].0, boxes[i].1 + HEADER + ROW * r as i32 + ROW / 2))
    };

    let names = tables
        .iter()
        .map(|t| t.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let id = th.id;
    let mut s = String::new();
    let _ = write!(
        s,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by src/erd.rs from the migrated schema; do not edit. Rebuild: UPDATE_DIAGRAMS=1 cargo nextest run erd -->
<svg viewBox="0 0 {WIDTH} {height}" xmlns="http://www.w3.org/2000/svg" role="img" aria-labelledby="{id}-title {id}-desc" id="{id}-root">
<title id="{id}-title">CRMS database schema</title>
<desc id="{id}-desc">Entity-relationship diagram of the Postgres tables ({names}), their columns and types, primary keys and foreign keys.</desc>
<style>
#{id}-root {{ color-scheme: {scheme}; }}
#{id}-root .table {{ animation: {id}-in 400ms {EASE_OUT} backwards; }}
#{id}-root .fk {{ stroke-dasharray: 1; animation: {id}-draw 600ms {EASE_IN_OUT} backwards; }}
#{id}-root .end {{ animation: {id}-in 200ms {EASE_OUT} backwards; }}
@keyframes {id}-in {{ from {{ opacity: 0; }} }}
@keyframes {id}-draw {{ from {{ stroke-dashoffset: 1; }} }}
@media (prefers-reduced-motion: reduce) {{ #{id}-root * {{ animation: none !important; }} }}
</style>
<rect width="100%" height="100%" fill="{paper}"/>
<text x="{MARGIN}" y="{label_y}" fill="{muted}" font-size="9" font-family="{MONO}" letter-spacing="0.14em">POSTGRES SCHEMA · {count} TABLES</text>
"#,
        scheme = th.scheme,
        paper = th.paper,
        muted = th.muted,
        label_y = MARGIN + 8,
        count = tables.len(),
    );

    let fade = 120; // ms between tables
    for (i, (t, &(x, y))) in tables.iter().zip(&boxes).enumerate() {
        let h = HEADER + ROW * t.columns.len() as i32 + 8;
        let _ = writeln!(
            s,
            r#"<g class="table" style="animation-delay: {d}ms">
<rect x="{x}.5" y="{y}.5" width="{w}" height="{h}" rx="8" fill="{paper}" stroke="{border}"/>
<path d="M{x}.5 {hy}.5 v-{hr} a8 8 0 0 1 8 -8 h{hw} a8 8 0 0 1 8 8 v{hr} z" fill="{header}"/>
<line x1="{x}" y1="{hy}.5" x2="{x2}" y2="{hy}.5" stroke="{border}"/>
<text x="{tx}" y="{ty}" fill="{ink}" font-size="13" font-weight="600" font-family="{SANS}">{name}</text>"#,
            d = i as i32 * fade,
            paper = th.paper,
            border = th.border,
            header = th.header,
            ink = th.ink,
            hy = y + HEADER - 4,
            hr = HEADER - 4 - 8,
            hw = w - 16,
            x2 = x + w,
            tx = x + 12,
            ty = y + 21,
            name = esc(&t.name),
        );
        for (r, c) in t.columns.iter().enumerate() {
            let cy = y + HEADER + ROW * r as i32 + 15;
            let fk = fks.iter().any(|f| f.0 == t.name && f.1 == c.name);
            let key = match (c.pk, fk) {
                (true, _) => format!(
                    r#"<text x="{}" y="{cy}" fill="{}" font-size="8" font-weight="600" font-family="{MONO}">PK</text>"#,
                    x + 12,
                    th.accent
                ),
                (false, true) => format!(
                    r#"<text x="{}" y="{cy}" fill="{}" font-size="8" font-weight="600" font-family="{MONO}">FK</text>"#,
                    x + 12,
                    th.muted
                ),
                _ => String::new(),
            };
            let _ = writeln!(
                s,
                r#"{key}<text x="{nx}" y="{cy}" fill="{ink}" font-size="11" font-family="{MONO}">{name}</text><text x="{rx}" y="{cy}" fill="{muted}" font-size="10" font-family="{MONO}" text-anchor="end">{ty}</text>"#,
                nx = x + 32,
                rx = x + w - 12,
                ink = th.ink,
                muted = th.muted,
                name = esc(&c.name),
                ty = esc(&c.ty),
            );
        }
        s.push_str("</g>\n");
    }

    let start = tables.len() as i32 * fade + 200;
    for (i, (table, column, ftable, fcolumn)) in fks.iter().enumerate() {
        let (Some((sx, sy)), Some((tx, ty))) = (row_y(table, column), row_y(ftable, fcolumn))
        else {
            continue;
        };
        // Leave from the side facing the target; a table in the same column loops out the right.
        let (x1, x2, c1, c2) = match sx.cmp(&tx) {
            std::cmp::Ordering::Less => (sx + w, tx, sx + w + GAP / 2, tx - GAP / 2),
            std::cmp::Ordering::Greater => (sx, tx + w, sx - GAP / 2, tx + w + GAP / 2),
            std::cmp::Ordering::Equal => (sx + w, tx + w, sx + w + GAP / 2, tx + w + GAP / 2),
        };
        let d = start + i as i32 * 300;
        let _ = writeln!(
            s,
            r#"<path class="fk" pathLength="1" style="animation-delay: {d}ms" d="M{x1} {sy} C{c1} {sy} {c2} {ty} {x2} {ty}" fill="none" stroke="{accent}" stroke-width="1.5"/>
<circle class="end" style="animation-delay: {e}ms" cx="{x2}" cy="{ty}" r="3.5" fill="{accent}"/>"#,
            e = d + 600,
            accent = th.accent,
        );
    }
    s.push_str("</svg>\n");
    s
}

#[sqlx::test]
async fn erd_matches_the_migrated_schema(db: PgPool) {
    let (tables, fks) = read(&db).await.unwrap();
    assert!(tables.iter().any(|t| t.name == "users"), "migrations ran");
    for (th, file) in [(&LIGHT, "erd.svg"), (&DARK, "erd-dark.svg")] {
        let path = format!("{}/docs/media/{file}", env!("CARGO_MANIFEST_DIR"));
        let fresh = svg(&tables, &fks, th);
        assert_eq!(fresh, svg(&tables, &fks, th), "output is stable");
        if std::env::var_os("UPDATE_DIAGRAMS").is_some() {
            std::fs::write(&path, &fresh).unwrap();
        } else {
            let committed = std::fs::read_to_string(&path).unwrap_or_default();
            assert!(
                committed == fresh,
                "docs/media/{file} is stale: the schema changed. Rebuild with \
                 `UPDATE_DIAGRAMS=1 cargo nextest run erd` and commit the SVGs."
            );
        }
    }
}

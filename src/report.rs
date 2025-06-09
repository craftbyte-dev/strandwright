//! A written report on an order book, in Markdown: the orders, how each rope is to be made,
//! the runs of the walk, the schedule, the costs and anything the check found.

use std::fmt::Write as _;

use crate::book::Book;
use crate::check;
use crate::cost;
use crate::error::Result;
use crate::plan;
use crate::schedule;
use crate::units::{self, Dimension, System};

/// A Markdown table from a header and rows.
fn table(head: &[&str], rows: &[Vec<String>]) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "| {} |", head.join(" | "));
    let _ = writeln!(s, "|{}", head.iter().map(|_| "---|").collect::<String>());
    for r in rows {
        let _ = writeln!(s, "| {} |", r.join(" | "));
    }
    s
}

/// The report for a book, in a system of units.
pub fn report(book: &Book, sys: System) -> Result<String> {
    report_with(book, sys, &[])
}

/// Draw every order's cross section into a directory, named by order, and return the
/// links for the report: (order, file name).
pub fn draw_sections(
    book: &Book,
    sys: System,
    dir: &std::path::Path,
) -> Result<Vec<(String, String)>> {
    std::fs::create_dir_all(dir).map_err(|e| crate::error::Error::io(dir, e))?;
    let mut links = Vec::new();
    for o in &book.orders {
        let d = o.design()?;
        let title = format!(
            "{} {} {} for {}",
            sys.size(d.geometry.diameter),
            o.spec.fibre.name,
            o.spec.construction.kind.name(),
            o.id
        );
        let name: String =
            o.id.chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
        let file = format!("{name}.svg");
        crate::svg::save(
            &dir.join(&file),
            &crate::drawings::section(&d.rope, &title)?,
        )?;
        links.push((o.id.clone(), file));
    }
    Ok(links)
}

/// The report, each order's section linked from its drawing where one is given.
pub fn report_with(book: &Book, sys: System, drawings: &[(String, String)]) -> Result<String> {
    let r = &book.ropery;
    let mut s = String::new();
    let (l, m, f) = (Dimension::Length, Dimension::Mass, Dimension::Force);
    let _ = writeln!(s, "# {}: order book\n", r.name);
    let _ = writeln!(
        s,
        "A walk of {} with {} hands, forming at {} rpm and laying at {} rpm ({}).\n",
        sys.show(l, r.walk.length),
        r.crew,
        units::fixed(r.forming, 0),
        units::fixed(r.laying, 0),
        r.method.name()
    );
    let _ = writeln!(s, "## Orders\n");
    let mut rows = Vec::new();
    for o in &book.orders {
        let d = o.design()?;
        rows.push(vec![
            o.id.clone(),
            o.customer.clone(),
            format!(
                "{} {} {}",
                sys.size(d.geometry.diameter),
                o.spec.fibre.name,
                o.spec.construction.kind.name()
            ),
            format!("{} x {}", o.count, sys.show(l, o.length)),
            o.due.map_or("-".to_string(), |d| d.to_string()),
        ]);
    }
    s.push_str(&table(
        &["order", "customer", "rope", "ropes", "due"],
        &rows,
    ));
    let _ = writeln!(s, "\n## How each rope is made\n");
    for o in &book.orders {
        let d = o.design()?;
        let g = &d.geometry;
        let y = d.rope.yarn();
        let st = crate::strength::breaking_force(&d.rope)?.force;
        let guide = crate::strength::guide(d.rope.fibre, d.rope.construction.kind, g.diameter)?;
        let _ = writeln!(s, "### {} for {}\n", o.id, o.customer);
        if let Some((_, file)) = drawings.iter().find(|(id, _)| *id == o.id) {
            let _ = writeln!(s, "![{} cut square]({file})\n", o.id);
        }
        let _ = writeln!(s, "- {}", d.rope.construction.describe());
        let _ = writeln!(
            s,
            "- yarn: {} at {} tpm, {} yarns a strand",
            sys.show(Dimension::LinearDensity, d.rope.yarn_tex),
            units::fixed(y.twist, 1),
            d.rope.yarns
        );
        let _ = writeln!(
            s,
            "- strands {} mm at {} tpm; lay {} mm a turn",
            units::fixed(g.strand_diameter * 1e3, 1),
            units::fixed(g.strand_twist, 1),
            units::fixed(g.lay_length * 1e3, 0)
        );
        let _ = writeln!(s, "- weighs {} a 100 m", sys.show(m, g.mass * 100.0));
        let _ = writeln!(s, "- breaks at {}", sys.show(f, st.min(guide)));
        if o.load.is_some() || o.use_.is_some() {
            let _ = writeln!(
                s,
                "- carries {} at work",
                sys.show(f, check::working_load(o)?)
            );
        }
        if let Some(t) = o.tar {
            let _ = writeln!(s, "- yarn {} tarred", t.name());
        }
        if !o.ends.is_empty() {
            let ends: Vec<&str> = o.ends.iter().map(|k| k.name()).collect();
            let _ = writeln!(s, "- ends: {}", ends.join(" and "));
        }
        s.push('\n');
    }
    let runs = plan::runs(book)?;
    let _ = writeln!(s, "## Runs of the walk\n");
    let rows: Vec<Vec<String>> = runs
        .iter()
        .enumerate()
        .map(|(i, run)| {
            let pieces: Vec<String> = run
                .pieces
                .iter()
                .map(|p| format!("{}/{}", p.order, p.number))
                .collect();
            vec![
                (i + 1).to_string(),
                pieces.join(" "),
                sys.show(l, run.rope),
                sys.show(l, run.drawn),
            ]
        })
        .collect();
    s.push_str(&table(&["run", "pieces", "laid", "drawn out"], &rows));
    let needs = plan::needs(book, &runs);
    let _ = writeln!(s, "\n## Fibre\n");
    let rows: Vec<Vec<String>> = needs
        .iter()
        .map(|n| {
            vec![
                n.fibre.name.to_string(),
                sys.show(m, n.fibre_mass),
                sys.show(m, n.held),
                sys.show(m, n.short()),
            ]
        })
        .collect();
    s.push_str(&table(&["fibre", "needed", "held", "to buy"], &rows));
    if book.ropery.start.is_some() {
        let _ = writeln!(s, "\n## Schedule\n");
        let slots = schedule::schedule(book, &runs, None)?;
        let rows: Vec<Vec<String>> = slots
            .iter()
            .map(|sl| {
                vec![
                    (sl.run + 1).to_string(),
                    runs[sl.run].orders().join(" "),
                    sl.start_date.to_string(),
                    sl.end_date.to_string(),
                    sl.late()
                        .map_or("on time".to_string(), |d| format!("{d} days late")),
                ]
            })
            .collect();
        s.push_str(&table(&["run", "orders", "starts", "done", ""], &rows));
    }
    let _ = writeln!(s, "\n## Costs, in {}\n", r.currency);
    let rows: Vec<Vec<String>> = cost::costings(book, &runs)?
        .iter()
        .map(|c| {
            vec![
                c.order.clone(),
                units::fixed(c.cost(), 2),
                units::fixed(c.price(), 2),
            ]
        })
        .collect();
    s.push_str(&table(&["order", "cost", "price"], &rows));
    let found = check::check(book)?;
    let _ = writeln!(s, "\n## Check\n");
    if found.is_empty() {
        let _ = writeln!(s, "Nothing to look at.");
    } else {
        for x in found {
            let _ = writeln!(
                s,
                "- {} {}: {} ({})",
                x.severity.word(),
                x.order.as_deref().unwrap_or("book"),
                x.message,
                x.rule
            );
        }
    }
    Ok(s)
}

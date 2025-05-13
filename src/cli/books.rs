//! Commands that read an order book.

use super::*;

use crate::book::{self, Book};

/// Read an order book, and the units its report is written in: the book's own unless the
/// command line asked for imperial.
pub(super) fn open(path: &std::path::Path, imperial: bool) -> Result<(Book, System)> {
    let b = book::read(path)?;
    let sys = if imperial {
        System::Imperial
    } else {
        b.ropery.system
    };
    Ok((b, sys))
}

pub(super) fn info_command(
    path: &std::path::Path,
    imperial: bool,
    out: &mut dyn Write,
) -> Result<u8> {
    let (b, sys) = open(path, imperial)?;
    let r = &b.ropery;
    let l = Dimension::Length;
    let rows = vec![
        ("ropery", r.name.clone()),
        (
            "walk",
            format!(
                "{}, {} lost at each end",
                sys.show(l, r.walk.length),
                sys.show(l, r.walk.end_waste)
            ),
        ),
        (
            "hooks",
            format!(
                "forming {} rpm, laying {} rpm, {}",
                units::fixed(r.forming, 0),
                units::fixed(r.laying, 0),
                r.method.name()
            ),
        ),
        (
            "spinning",
            format!(
                "{} frames of {} an hour",
                r.spinners,
                sys.show(Dimension::Mass, r.spin_per_hour)
            ),
        ),
        (
            "crew",
            format!(
                "{} for {} hours a day at {} {} an hour",
                r.crew,
                units::fixed(r.hours, 1),
                units::fixed(r.wage, 2),
                r.currency
            ),
        ),
        (
            "starts",
            r.start.map_or("not set".to_string(), |d| d.to_string()),
        ),
    ];
    write_out(out, &table::pairs(&rows))?;
    if !b.stock.is_empty() {
        let mut t = Table::new(&["fibre", "held", "price a kg"]);
        for s in &b.stock {
            t.row(vec![
                s.fibre.name.to_string(),
                sys.show(Dimension::Mass, s.held),
                format!("{} {}", units::fixed(s.price, 2), r.currency),
            ]);
        }
        write_out(out, "\n")?;
        write_out(out, &t.render())?;
    }
    let mut t = Table::new(&[
        "order", "customer", "rope", "length", "ropes", "yarns", "weight", "due",
    ])
    .text_columns(&[1, 2]);
    let mut weight = 0.0;
    for o in &b.orders {
        let d = o.design()?;
        let w = d.geometry.mass * o.total_length();
        weight += w;
        t.row(vec![
            o.id.clone(),
            o.customer.clone(),
            format!(
                "{} {} {}",
                sys.size(d.geometry.diameter),
                o.spec.fibre.name,
                o.spec.construction.kind.name()
            ),
            sys.show(l, o.length),
            o.count.to_string(),
            d.rope.yarns.to_string(),
            sys.show(Dimension::Mass, w),
            o.due.map_or(String::new(), |d| d.to_string()),
        ]);
    }
    write_out(out, "\n")?;
    write_out(out, &t.render())?;
    write_out(
        out,
        &format!(
            "\n{} orders, {} of rope to make\n",
            b.orders.len(),
            sys.show(Dimension::Mass, weight)
        ),
    )?;
    Ok(0)
}

/// A make of rope in a few words.
pub(super) fn make_text(d: &crate::design::Design, sys: System) -> String {
    format!(
        "{} {} {}",
        sys.size(d.geometry.diameter),
        d.rope.fibre.name,
        d.rope.construction.kind.name()
    )
}

pub(super) fn plan_command(
    path: &std::path::Path,
    csv: Option<&std::path::Path>,
    imperial: bool,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::plan;
    let (b, sys) = open(path, imperial)?;
    let runs = plan::runs(&b)?;
    let l = Dimension::Length;
    let w = &b.ropery.walk;
    let mut t =
        Table::new(&["run", "rope", "pieces", "laid", "drawn out", ""]).text_columns(&[1, 2, 5]);
    let mut over = 0;
    for (i, run) in runs.iter().enumerate() {
        let pieces: Vec<String> = run
            .pieces
            .iter()
            .map(|p| format!("{}/{}", p.order, p.number))
            .collect();
        let mark = if run.too_long(w) {
            over += 1;
            "longer than the walk".to_string()
        } else {
            format!("{} spare", sys.show(l, w.length - run.drawn))
        };
        t.row(vec![
            (i + 1).to_string(),
            make_text(&run.design, sys),
            pieces.join(" "),
            sys.show(l, run.rope),
            sys.show(l, run.drawn),
            mark,
        ]);
    }
    write_out(
        out,
        &format!(
            "{} runs of the {} walk\n\n",
            runs.len(),
            sys.show(l, w.length)
        ),
    )?;
    write_out(out, &t.render())?;
    if let Some(p) = csv {
        let rows: Vec<Vec<String>> = runs
            .iter()
            .enumerate()
            .flat_map(|(i, run)| {
                run.pieces.iter().map(move |pc| {
                    vec![
                        (i + 1).to_string(),
                        pc.order.clone(),
                        pc.number.to_string(),
                        run.design.rope.fibre.name.to_string(),
                        format!("{:.4}", run.design.geometry.diameter),
                        format!("{:.3}", pc.cut),
                        format!("{:.3}", run.drawn),
                    ]
                })
            })
            .collect();
        crate::csv::save(
            p,
            &[
                "run",
                "order",
                "rope",
                "fibre",
                "diameter_m",
                "cut_m",
                "drawn_m",
            ],
            &rows,
        )?;
        write_out(out, &format!("\nruns written to {}\n", p.display()))?;
    }
    let m = Dimension::Mass;
    let mut n = Table::new(&["fibre", "yarn", "fibre", "held", "to buy"]);
    for need in plan::needs(&b, &runs) {
        n.row(vec![
            need.fibre.name.to_string(),
            sys.show(m, need.yarn),
            sys.show(m, need.fibre_mass),
            sys.show(m, need.held),
            if need.short() > 0.0 {
                sys.show(m, need.short())
            } else {
                "none".to_string()
            },
        ]);
    }
    write_out(out, "\n")?;
    write_out(out, &n.render())?;
    if over > 0 {
        write_out(
            out,
            &format!("\n{over} runs need more walk than {} has\n", b.ropery.name),
        )?;
        return Ok(3);
    }
    Ok(0)
}

pub(super) fn schedule_command(
    path: &std::path::Path,
    from: Option<&str>,
    csv: Option<&std::path::Path>,
    imperial: bool,
    out: &mut dyn Write,
) -> Result<u8> {
    use crate::{date::Date, plan, schedule};
    let (b, sys) = open(path, imperial)?;
    let runs = plan::runs(&b)?;
    let from = from.map(Date::parse).transpose()?;
    let slots = schedule::schedule(&b, &runs, from)?;
    let mut t = Table::new(&[
        "run", "rope", "orders", "spin", "walk", "starts", "done", "due", "",
    ])
    .text_columns(&[1, 2, 8]);
    let mut late = 0;
    for s in &slots {
        let run = &runs[s.run];
        let mark = match s.late() {
            Some(days) => {
                late += 1;
                format!("{days} days late")
            }
            None => String::new(),
        };
        t.row(vec![
            (s.run + 1).to_string(),
            make_text(&run.design, sys),
            run.orders().join(" "),
            format!("{} h", units::fixed(s.work.spinning, 1)),
            format!("{} h", units::fixed(s.work.walk(), 1)),
            s.start_date.to_string(),
            s.end_date.to_string(),
            s.due.map_or(String::new(), |d| d.to_string()),
            mark,
        ]);
    }
    write_out(out, &t.render())?;
    if let Some(p) = csv {
        let rows: Vec<Vec<String>> = slots
            .iter()
            .map(|s| {
                vec![
                    (s.run + 1).to_string(),
                    runs[s.run].orders().join(" "),
                    format!("{:.2}", s.work.spinning),
                    format!("{:.2}", s.work.drawing),
                    format!("{:.2}", s.work.laying),
                    format!("{:.2}", s.work.finishing),
                    s.start_date.to_string(),
                    s.end_date.to_string(),
                    s.due.map_or(String::new(), |d| d.to_string()),
                    s.late().map_or(String::new(), |d| d.to_string()),
                ]
            })
            .collect();
        crate::csv::save(
            p,
            &[
                "run",
                "orders",
                "spinning_h",
                "drawing_h",
                "laying_h",
                "finishing_h",
                "starts",
                "done",
                "due",
                "days_late",
            ],
            &rows,
        )?;
    }
    let walk: f64 = slots.iter().map(|s| s.work.walk()).sum();
    let last = slots.iter().map(|s| s.end_date).max();
    write_out(
        out,
        &format!(
            "\n{} hours on the walk, {} working days; done by {}\n",
            units::fixed(walk, 1),
            units::fixed(walk / b.ropery.hours, 1),
            last.map_or("-".to_string(), |d| d.to_string())
        ),
    )?;
    if late > 0 {
        write_out(out, &format!("{late} runs finish after their due date\n"))?;
        return Ok(3);
    }
    Ok(0)
}

pub(super) fn cost_command(
    path: &std::path::Path,
    imperial: bool,
    out: &mut dyn Write,
) -> Result<u8> {
    let (b, sys) = open(path, imperial)?;
    let runs = crate::plan::runs(&b)?;
    let costs = crate::cost::costings(&b, &runs)?;
    let cur = &b.ropery.currency;
    let money = |v: f64| units::fixed(v, 2);
    let mut t = Table::new(&[
        "order", "fibre", "tar", "labour", "overhead", "cost", "price", "a metre",
    ]);
    let (mut cost, mut price) = (0.0, 0.0);
    let mut unpriced = Vec::new();
    for c in &costs {
        cost += c.cost();
        price += c.price();
        if c.unpriced {
            unpriced.push(c.order.clone());
        }
        let per = match sys {
            System::Metric => c.per_metre(),
            System::Imperial => c.per_metre() * units::FATHOM,
        };
        t.row(vec![
            c.order.clone(),
            money(c.fibre),
            money(c.tar),
            money(c.labour),
            money(c.overhead),
            money(c.cost()),
            money(c.price()),
            money(per),
        ]);
    }
    let per = match sys {
        System::Metric => "a metre",
        System::Imperial => "a fathom",
    };
    write_out(out, &format!("in {cur}, the last column {per}\n\n"))?;
    write_out(out, &t.render())?;
    write_out(
        out,
        &format!(
            "\ncost {} {cur}, priced at {} {cur} with a margin of {}\n",
            money(cost),
            money(price),
            percent(b.ropery.margin, 0)
        ),
    )?;
    if !unpriced.is_empty() {
        write_out(
            out,
            &format!(
                "no fibre price for {}: their fibre is not costed\n",
                unpriced.join(", ")
            ),
        )?;
        return Ok(3);
    }
    Ok(0)
}

pub(super) fn check_command(
    path: &std::path::Path,
    imperial: bool,
    out: &mut dyn Write,
) -> Result<u8> {
    let (b, _) = open(path, imperial)?;
    let found = crate::check::check(&b)?;
    if found.is_empty() {
        write_out(
            out,
            &format!(
                "{}: {} orders, nothing to look at\n",
                b.ropery.name,
                b.orders.len()
            ),
        )?;
        return Ok(0);
    }
    let mut t = Table::new(&["", "order", "rule", "finding"]).text_columns(&[1, 2, 3]);
    for f in &found {
        t.row(vec![
            f.severity.word().to_string(),
            f.order.clone().unwrap_or_default(),
            f.rule.to_string(),
            f.message.clone(),
        ]);
    }
    write_out(out, &t.render())?;
    let faults = found
        .iter()
        .filter(|f| f.severity == crate::check::Severity::Fault)
        .count();
    write_out(
        out,
        &format!("\n{faults} faults, {} warnings\n", found.len() - faults),
    )?;
    Ok(3)
}

pub(super) fn report_command(
    path: &std::path::Path,
    output: Option<&std::path::Path>,
    imperial: bool,
    out: &mut dyn Write,
) -> Result<u8> {
    let (b, sys) = open(path, imperial)?;
    let text = crate::report::report(&b, sys)?;
    match output {
        Some(p) => {
            std::fs::write(p, &text).map_err(|e| Error::io(p, e))?;
            write_out(
                out,
                &format!(
                    "report on {} orders written to {}\n",
                    b.orders.len(),
                    p.display()
                ),
            )?;
        }
        None => write_out(out, &text)?,
    }
    Ok(0)
}

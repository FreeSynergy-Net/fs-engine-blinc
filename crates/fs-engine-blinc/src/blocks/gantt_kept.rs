//! What the drawer of the block `gantt` leaves out: exactly the bars and links the values call faulty, counted so the chart can say so.
//!
//! Pattern: Specification over `Gantt::problems` (the one check of the values lives in `fs-core-component`; this file only acts on it).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeSet;

use fs_core_compositor_component::Gantt;
use fs_core_compositor_component::gantt::GanttProblem;

/// The chart without its faulty bars and links, and how many were left out. A bar is faulty when it ends before it starts, shows a progress
/// above 100, stands on an unknown row or repeats the id of an earlier bar; a link is faulty when it ties a bar to itself or names a bar
/// that is not drawn. Nothing is clamped or repaired.
pub fn kept(chart: &Gantt) -> (Gantt, usize) {
    let problems = chart.problems();
    let bad_bar = |wanted: &str| {
        problems.iter().any(|p| match p {
            GanttProblem::EndBeforeStart(id)
            | GanttProblem::ProgressAbove100(id)
            | GanttProblem::UnknownRow(id) => id == wanted,
            _ => false,
        })
    };
    let repeated: BTreeSet<&str> = problems
        .iter()
        .filter_map(|p| match p {
            GanttProblem::DuplicateId(id) => Some(id.as_str()),
            _ => None,
        })
        .collect();
    let mut seen = BTreeSet::new();
    let bars: Vec<_> = chart
        .bars
        .iter()
        .filter(|bar| {
            let first = seen.insert(bar.id.as_str()) || !repeated.contains(bar.id.as_str());
            first && !bad_bar(&bar.id)
        })
        .cloned()
        .collect();
    let drawn: BTreeSet<&str> = bars.iter().map(|b| b.id.as_str()).collect();
    let links: Vec<_> = chart
        .links
        .iter()
        .filter(|l| {
            l.from != l.to && drawn.contains(l.from.as_str()) && drawn.contains(l.to.as_str())
        })
        .cloned()
        .collect();
    let left_out = chart.bars.len() - bars.len() + chart.links.len() - links.len();
    (
        Gantt {
            rows: chart.rows.clone(),
            bars,
            links,
        },
        left_out,
    )
}

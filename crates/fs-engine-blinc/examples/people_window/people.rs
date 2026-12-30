//! The sample people of the example (data only) and how they are read and ordered.

use crate::PEOPLE_COUNT;

/// Sample people: name, role, mail addresses, note.
pub const PEOPLE: [(&str, &str, &[&str], &str); PEOPLE_COUNT] = [
    (
        "Ada Lovelace",
        "Mathematician",
        &["ada@example.org", "countess@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper",
        "Admiral",
        &["grace@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing",
        "Logician",
        &["alan@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton",
        "Engineer",
        &["margaret@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra",
        "Scientist",
        &["edsger@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson",
        "Mathematician",
        &["katherine@example.org"],
        "computed the orbits",
    ),
    (
        "Ada Lovelace 2",
        "Mathematician",
        &["ada2@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 2",
        "Admiral",
        &["grace2@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 2",
        "Logician",
        &["alan2@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 2",
        "Engineer",
        &["margaret2@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 2",
        "Scientist",
        &["edsger2@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 2",
        "Mathematician",
        &["katherine2@example.org"],
        "computed the orbits",
    ),
    (
        "Ada Lovelace 3",
        "Mathematician",
        &["ada3@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 3",
        "Admiral",
        &["grace3@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 3",
        "Logician",
        &["alan3@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 3",
        "Engineer",
        &["margaret3@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 3",
        "Scientist",
        &["edsger3@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 3",
        "Mathematician",
        &["katherine3@example.org"],
        "computed the orbits",
    ),
    (
        "Ada Lovelace 4",
        "Mathematician",
        &["ada4@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 4",
        "Admiral",
        &["grace4@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 4",
        "Logician",
        &["alan4@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 4",
        "Engineer",
        &["margaret4@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 4",
        "Scientist",
        &["edsger4@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 4",
        "Mathematician",
        &["katherine4@example.org"],
        "computed the orbits",
    ),
    (
        "Ada Lovelace 5",
        "Mathematician",
        &["ada5@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 5",
        "Admiral",
        &["grace5@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 5",
        "Logician",
        &["alan5@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 5",
        "Engineer",
        &["margaret5@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 5",
        "Scientist",
        &["edsger5@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 5",
        "Mathematician",
        &["katherine5@example.org"],
        "computed the orbits",
    ),
];

/// The text of one field of one person (the first mail address for the field Mail).
pub fn field(person: usize, field: usize) -> &'static str {
    let (name, role, mails, note) = PEOPLE[person];
    match field {
        0 => name,
        1 => role,
        2 => mails.first().copied().unwrap_or(""),
        _ => note,
    }
}

/// The people in the order of the sort: the first press on a head sorts that field ascending, the next press reverses it.
pub fn order(sort: Option<(usize, bool)>) -> Vec<usize> {
    let mut people: Vec<usize> = (0..PEOPLE.len()).collect();
    if let Some((by, ascending)) = sort {
        people.sort_by(|a, b| field(*a, by).cmp(field(*b, by)));
        if !ascending {
            people.reverse();
        }
    }
    people
}

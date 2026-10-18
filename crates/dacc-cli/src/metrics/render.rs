//! Вывод метрик потока: строка текста и объект JSON на каждый показатель из
//! одних и тех же значений. Порядок ключей и форматирование чисел фиксированы
//! (целочисленная арифметика [`super::stats`], отсортированные карты), поэтому
//! вывод побайтово повторяется.

use super::debt::{Point, Trend};
use super::flow::{Claims, Cycle, Flow, Intakes, PerWork, Service};
use super::stats;
use crate::format::string;
use crate::outcome::optional;
use std::fmt::Display;

/// Число или `null`.
fn number<T: Display>(value: Option<T>) -> String {
    value.map_or_else(|| "null".to_owned(), |value| value.to_string())
}

/// Объект `{"работа":число,…}` по порядку карты.
fn map<'a>(pairs: impl Iterator<Item = (&'a String, String)>) -> String {
    let body: Vec<String> = pairs
        .map(|(work, value)| format!("{}:{value}", string(work)))
        .collect();
    format!("{{{}}}", body.join(","))
}

impl PerWork {
    fn text(&self) -> String {
        let (landed, commits) = (self.landed(), self.commits());
        let Some(mean) = stats::ratio(commits, landed) else {
            return "commits per work: none (no landed works)".to_owned();
        };
        let sorted = self.sorted();
        let (busiest, most) = self.busiest().unwrap_or(("-", 0));
        format!(
            "commits per work: {mean} over {landed} landed works ({commits} commits, p50 {}, max {most} in {busiest}, {} in one commit, {} without commits)",
            number(stats::nearest_rank(&sorted, 50)),
            self.in_one_commit(),
            self.without_commits(),
        )
    }

    fn json(&self) -> String {
        let sorted = self.sorted();
        let busiest = self.busiest();
        format!(
            "{{\"landed\":{},\"commits\":{},\"mean\":{},\"p50\":{},\"max\":{},\"max_work\":{},\"one_commit\":{},\"without_commits\":{},\"by_work\":{}}}",
            self.landed(),
            self.commits(),
            number(stats::ratio(self.commits(), self.landed())),
            number(stats::nearest_rank(&sorted, 50)),
            number(busiest.map(|(_, most)| most)),
            optional(busiest.map(|(work, _)| work)),
            self.in_one_commit(),
            self.without_commits(),
            map(self.by_work.iter().map(|(work, n)| (work, n.to_string()))),
        )
    }
}

impl Service {
    fn text(&self) -> String {
        match stats::permille(self.service, self.total) {
            Some(share) => format!(
                "service commits: {} of {} ({}%)",
                self.service,
                self.total,
                stats::percent(share)
            ),
            None => format!("service commits: {} of {}", self.service, self.total),
        }
    }

    fn json(&self) -> String {
        format!(
            "{{\"service\":{},\"total\":{},\"permille\":{}}}",
            self.service,
            self.total,
            number(stats::permille(self.service, self.total)),
        )
    }
}

impl Cycle {
    fn text(&self) -> String {
        let measured = self.measured.len();
        let head = format!(
            "cycle time: {measured} of {} landed works measured",
            measured + self.unmeasured
        );
        let sorted = self.sorted();
        let (Some(p50), Some(p90), Some((slowest, max))) = (
            stats::nearest_rank(&sorted, 50),
            stats::nearest_rank(&sorted, 90),
            self.slowest(),
        ) else {
            return head;
        };
        format!(
            "{head}, p50 {}, p90 {}, max {} ({slowest})",
            stats::duration(p50),
            stats::duration(p90),
            stats::duration(max)
        )
    }

    fn json(&self) -> String {
        let sorted = self.sorted();
        format!(
            "{{\"measured\":{},\"unmeasured\":{},\"p50_seconds\":{},\"p90_seconds\":{},\"max_seconds\":{},\"by_work\":{}}}",
            self.measured.len(),
            self.unmeasured,
            number(stats::nearest_rank(&sorted, 50)),
            number(stats::nearest_rank(&sorted, 90)),
            number(sorted.last()),
            map(self.measured.iter().map(|(work, n)| (work, n.to_string()))),
        )
    }
}

impl Claims {
    fn text(&self) -> String {
        let note = if self.capacity_set {
            ""
        } else {
            " (verification_capacity is not set: the default)"
        };
        let head = format!(
            "claims in flight: {} of {}{note}",
            self.flights.len(),
            self.capacity
        );
        if self.flights.is_empty() {
            return head;
        }
        let items: Vec<String> = self
            .flights
            .iter()
            .map(|flight| {
                let who = flight.worktree.as_deref().map_or_else(
                    || "started here".to_owned(),
                    |tree| format!("claimed by {tree}"),
                );
                let when = flight.claimed_at.as_deref().map_or_else(
                    || "claim time unknown".to_owned(),
                    |at| format!("claimed {at}"),
                );
                format!("{} {who}, {when}", flight.work)
            })
            .collect();
        format!("{head}: {}", items.join("; "))
    }

    fn json(&self) -> String {
        let works: Vec<String> = self
            .flights
            .iter()
            .map(|flight| {
                format!(
                    "{{\"work\":{},\"state\":{},\"worktree\":{},\"claimed_at\":{}}}",
                    string(&flight.work),
                    string(if flight.worktree.is_some() {
                        "claimed"
                    } else {
                        "started"
                    }),
                    optional(flight.worktree.as_deref()),
                    optional(flight.claimed_at.as_deref()),
                )
            })
            .collect();
        format!(
            "{{\"capacity\":{},\"capacity_set\":{},\"in_flight\":{},\"works\":[{}]}}",
            self.capacity,
            self.capacity_set,
            self.flights.len(),
            works.join(",")
        )
    }
}

impl Point {
    fn text(&self) -> String {
        match &self.known {
            Ok(known) => known.to_string(),
            Err(_) => "?".to_owned(),
        }
    }

    fn json(&self) -> String {
        let (known, error) = match &self.known {
            Ok(known) => (known.to_string(), String::new()),
            Err(reason) => ("null".to_owned(), format!(",\"error\":{}", string(reason))),
        };
        format!(
            "{{\"commit\":{},\"at\":{},\"known\":{known}{error}}}",
            string(&self.commit),
            string(&self.at),
        )
    }
}

impl Trend {
    fn text(&self) -> String {
        let now = match &self.now {
            Ok(known) => known.to_string(),
            Err(reason) => format!("unknown ({reason})"),
        };
        let capacity = self.capacity.map_or_else(
            || "no debt_capacity".to_owned(),
            |c| format!("debt_capacity {c}"),
        );
        let head = format!("known debt: {now} now, {capacity}");
        if self.points.is_empty() {
            return format!("{head}; no {}", self.scope);
        }
        let points: Vec<String> = self.points.iter().map(Point::text).collect();
        let unreadable: Vec<String> = self
            .points
            .iter()
            .filter_map(|point| Some(format!("{}: {}", point.commit, point.known.as_ref().err()?)))
            .collect();
        let mut text = format!(
            "{head}; at the last {} {}: {}",
            self.points.len(),
            self.scope,
            points.join(", ")
        );
        if !unreadable.is_empty() {
            text.push_str(&format!(" (? not counted — {})", unreadable.join("; ")));
        }
        text
    }

    fn json(&self) -> String {
        let (now, error) = match &self.now {
            Ok(known) => (known.to_string(), String::new()),
            Err(reason) => (
                "null".to_owned(),
                format!(",\"now_error\":{}", string(reason)),
            ),
        };
        let points: Vec<String> = self.points.iter().map(Point::json).collect();
        format!(
            "{{\"now\":{now}{error},\"capacity\":{},\"scope\":{},\"points\":[{}]}}",
            number(self.capacity),
            string(&self.scope),
            points.join(",")
        )
    }
}

impl Intakes {
    fn text(&self) -> String {
        let open = match &self.open {
            Err(reason) => return format!("intakes: unreadable ({reason})"),
            Ok(open) => open,
        };
        let head = format!("intakes: {} open", open.len());
        if open.is_empty() {
            return head;
        }
        let items: Vec<String> = open
            .iter()
            .map(|intake| {
                let opened = intake.opened.as_deref().unwrap_or("unknown");
                match intake.age_days {
                    Some(age) => format!("{} {age} days (opened {opened})", intake.id),
                    None => format!("{} age unknown (opened {opened})", intake.id),
                }
            })
            .collect();
        match &self.judged_day {
            Some(day) => format!("{head}, judged at {day}: {}", items.join(", ")),
            None => format!("{head}, no committer date: {}", items.join(", ")),
        }
    }

    fn json(&self) -> String {
        let day = optional(self.judged_day.as_deref());
        match &self.open {
            Err(reason) => format!(
                "{{\"judged_day\":{day},\"open\":null,\"oldest_days\":null,\"items\":[],\"error\":{}}}",
                string(reason)
            ),
            Ok(open) => {
                let items: Vec<String> = open
                    .iter()
                    .map(|intake| {
                        format!(
                            "{{\"id\":{},\"opened\":{},\"due\":{},\"age_days\":{}}}",
                            string(&intake.id),
                            optional(intake.opened.as_deref()),
                            string(&intake.due),
                            number(intake.age_days),
                        )
                    })
                    .collect();
                let oldest = open.iter().filter_map(|intake| intake.age_days).max();
                format!(
                    "{{\"judged_day\":{day},\"open\":{},\"oldest_days\":{},\"items\":[{}]}}",
                    open.len(),
                    number(oldest),
                    items.join(",")
                )
            }
        }
    }
}

impl Flow {
    /// Строки текстового ответа: по одной на показатель.
    pub(super) fn text(&self) -> Vec<String> {
        vec![
            self.per_work.text(),
            self.service.text(),
            self.cycle.text(),
            self.claims.text(),
            self.debt.text(),
            self.intakes.text(),
        ]
    }

    /// Объект `dacc-flow-metrics`: машинный ответ с теми же значениями.
    pub(super) fn json(&self) -> String {
        format!(
            "{{\"schema\":\"dacc-flow-metrics\",\"window\":{},\"commits_per_work\":{},\"service_commits\":{},\"cycle_time\":{},\"claims\":{},\"known_debt\":{},\"intakes\":{}}}",
            self.window.json(),
            self.per_work.json(),
            self.service.json(),
            self.cycle.json(),
            self.claims.json(),
            self.debt.json(),
            self.intakes.json(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::flow::OpenIntake;
    use super::*;
    use std::collections::BTreeMap;

    /// Пустой репозиторий: ни приземлённых работ, ни коммитов — вывод называет
    /// «нет», а JSON несёт `null`, а не выдуманные нули.
    #[test]
    fn an_empty_history_prints_none_and_null() {
        let per_work = PerWork {
            by_work: BTreeMap::new(),
        };
        assert_eq!(per_work.text(), "commits per work: none (no landed works)");
        assert_eq!(
            per_work.json(),
            "{\"landed\":0,\"commits\":0,\"mean\":null,\"p50\":null,\"max\":null,\"max_work\":null,\"one_commit\":0,\"without_commits\":0,\"by_work\":{}}"
        );
        let service = Service {
            service: 0,
            total: 0,
        };
        assert_eq!(service.text(), "service commits: 0 of 0");
        assert_eq!(
            service.json(),
            "{\"service\":0,\"total\":0,\"permille\":null}"
        );
        let cycle = Cycle {
            measured: BTreeMap::new(),
            unmeasured: 3,
        };
        assert_eq!(cycle.text(), "cycle time: 0 of 3 landed works measured");
        assert!(cycle.json().contains(
            "\"p50_seconds\":null,\"p90_seconds\":null,\"max_seconds\":null,\"by_work\":{}"
        ));
    }

    /// Заявка без даты открытия и день без коммитов называют возраст
    /// неизвестным; нечитаемая запись — причина вместо числа.
    #[test]
    fn intake_ages_can_be_unknown_and_records_unreadable() {
        let open = |id: &str, opened: Option<&str>, age| OpenIntake {
            id: id.to_owned(),
            opened: opened.map(str::to_owned),
            due: "2026-10-30".to_owned(),
            age_days: age,
        };
        let known = Intakes {
            judged_day: Some("2026-10-05".to_owned()),
            open: Ok(vec![
                open("i-a", Some("2026-09-20"), Some(15)),
                open("i-b", None, None),
            ]),
        };
        assert_eq!(
            known.text(),
            "intakes: 2 open, judged at 2026-10-05: i-a 15 days (opened 2026-09-20), i-b age unknown (opened unknown)"
        );
        assert!(known.json().contains("\"oldest_days\":15"));
        assert!(known
            .json()
            .contains("{\"id\":\"i-b\",\"opened\":null,\"due\":\"2026-10-30\",\"age_days\":null}"));
        let headless = Intakes {
            judged_day: None,
            open: Ok(vec![open("i-b", None, None)]),
        };
        assert!(headless.text().contains("no committer date"));
        assert!(headless.json().contains("\"judged_day\":null"));
        let broken = Intakes {
            judged_day: None,
            open: Err("i-x: no `outcome` field".to_owned()),
        };
        assert_eq!(
            broken.text(),
            "intakes: unreadable (i-x: no `outcome` field)"
        );
        assert!(broken.json().contains("\"open\":null"));
    }

    /// Точка долга, которую нельзя посчитать, названа причиной в тексте и в
    /// JSON — молчаливого пропуска нет.
    #[test]
    fn an_uncountable_debt_point_names_its_reason() {
        let trend = Trend {
            now: Ok(0),
            capacity: None,
            scope: "commits that touched doc/rule".to_owned(),
            points: vec![
                Point {
                    commit: "aaaaaaaaaaaa".to_owned(),
                    at: "2026-10-01T08:00:00Z".to_owned(),
                    known: Err("rule records: bad".to_owned()),
                },
                Point {
                    commit: "bbbbbbbbbbbb".to_owned(),
                    at: "2026-10-02T08:00:00Z".to_owned(),
                    known: Ok(2),
                },
            ],
        };
        let text = trend.text();
        assert!(
            text.contains(": ?, 2 (? not counted — aaaaaaaaaaaa: rule records: bad)"),
            "{text}"
        );
        assert!(text.contains("no debt_capacity"), "{text}");
        let json = trend.json();
        assert!(
            json.contains("\"known\":null,\"error\":\"rule records: bad\"}"),
            "{json}"
        );
        assert!(json.contains("\"known\":2}"), "{json}");
    }
}

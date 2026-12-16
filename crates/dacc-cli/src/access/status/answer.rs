//! Ответ `status`: собранное, сколько элементов каждого раздела помещается,
//! следующий шаг и итог — в JSON и в тексте.

use super::{json_list, text_items, text_section, Item, Rules, Stale};
use crate::access::form::json_string;
use crate::access::limitation;

/// Всё, что собрано для ответа.
pub(super) struct Found {
    pub(super) flight: Vec<Item>,
    pub(super) reviews: Vec<Item>,
    pub(super) stale: Stale,
    pub(super) rules: Rules,
    pub(super) intakes: Vec<Item>,
    pub(super) slices: Vec<Item>,
    pub(super) debt_line: Option<String>,
    pub(super) debt_json: String,
    pub(super) limitations: limitation::Census,
}

/// Собранное, сколько элементов каждого раздела помещается, следующий шаг и итог.
pub(super) struct Answer {
    pub(super) found: Found,
    pub(super) shown: [usize; 6],
    pub(super) next: String,
    pub(super) total: usize,
    pub(super) verdict: String,
}

impl Answer {
    pub(super) fn json(&self) -> String {
        let Found {
            flight,
            reviews,
            stale,
            rules,
            intakes,
            slices,
            debt_json,
            limitations,
            ..
        } = &self.found;
        let (shown, next, total, verdict) = (self.shown, &self.next, self.total, &self.verdict);
        let accepted = limitations.accepted;
        let unreadable = limitation::unreadable_json(&limitations.unreadable);
        let more = |all: usize, n: usize| all - n;
        // Ключ только у дерева старше инструмента: ответ прочих деревьев не меняется ни на байт.
        let pinned = stale.pinned.as_ref().map_or_else(String::new, |pinned| {
            format!(
                "\"generated\": {{\"led_by\": \"pin\", \"pin\": {}, \"tool\": {}}}, ",
                json_string(&pinned.tree),
                json_string(&pinned.tool)
            )
        });
        format!(
            "{{\"schema\": \"dacc-status\", \"in_flight\": {}, \"review_snapshots\": {}, \"stale\": {}, \"rules\": {{\"checked\": {}, \"note\": {}, \"members_checked\": {}, \"violations\": {}, \"members\": {}}}, \"debt\": {}, \"accepted_limitations\": {accepted}, {unreadable}\"intakes\": {}, \"slices_ready\": {}, \"more\": {{\"in_flight\": {}, \"review_snapshots\": {}, \"stale\": {}, \"rules\": {}, \"intakes\": {}, \"slices_ready\": {}}}, {pinned}\"next\": {}, \"items\": {total}, \"verdict\": {}}}\n",
            json_list(flight, shown[0]),
            json_list(reviews, shown[1]),
            json_list(&stale.items, shown[2]),
            rules.checked,
            json_string(&rules.note),
            rules.members,
            rules.violations,
            json_list(&rules.items, shown[3]),
            debt_json,
            json_list(intakes, shown[4]),
            json_list(slices, shown[5]),
            more(flight.len(), shown[0]),
            more(reviews.len(), shown[1]),
            more(stale.items.len(), shown[2]),
            more(rules.items.len(), shown[3]),
            more(intakes.len(), shown[4]),
            more(slices.len(), shown[5]),
            json_string(next),
            json_string(verdict),
        )
    }

    pub(super) fn text(&self) -> String {
        let Found {
            flight,
            reviews,
            stale,
            rules,
            intakes,
            slices,
            debt_line,
            limitations,
            ..
        } = &self.found;
        let (shown, next, verdict) = (self.shown, &self.next, &self.verdict);
        let mut out = String::new();
        text_section(&mut out, "in flight", "none", flight, shown[0]);
        text_section(&mut out, "review snapshots", "none", reviews, shown[1]);
        text_section(&mut out, "stale", "none", &stale.items, shown[2]);
        if rules.violations > 0 {
            // Заголовок несёт итог, чтобы ответ не молчал о нарушениях при усечённом списке.
            out.push_str(&format!("rules: {}\n", rules.note));
            text_items(&mut out, &rules.items, shown[3]);
        } else {
            text_section(&mut out, "rules", &rules.note, &rules.items, shown[3]);
        }
        text_section(&mut out, "intakes", "none", intakes, shown[4]);
        text_section(&mut out, "slices ready to close", "none", slices, shown[5]);
        if let Some(line) = debt_line {
            out.push_str(&format!("{line}\n"));
        }
        // Строка только при принятых ограничениях: чистое дерево не шумит.
        if limitations.accepted > 0 {
            out.push_str(&limitation::status_line(limitations.accepted));
        }
        // Нечитаемые статусы названы, но пунктами не считаются и выход не меняют.
        if !limitations.unreadable.is_empty() {
            out.push_str(&limitation::unreadable_line(&limitations.unreadable));
        }
        // Строка только у дерева старше инструмента: порождённое ведёт версия закрепления.
        if let Some(pinned) = &stale.pinned {
            out.push_str(&format!(
                "generated: the generated files {}: not checked, not regenerated; raise the pin to hand them to the tool\n",
                pinned.follows()
            ));
        }
        out.push_str(&format!("next: {next}\n{verdict}\n"));
        out
    }
}

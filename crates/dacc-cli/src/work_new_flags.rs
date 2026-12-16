//! Слоты флагов `work new`: значение каждого флага лежит в своём поле, и разбор
//! аргументов находит поле по имени флага.

/// Обязательные флаги и вид происхождения.
#[derive(Default)]
pub(crate) struct Named {
    pub(crate) slice: Option<String>,
    pub(crate) title: Option<String>,
    pub(crate) outcome: Option<String>,
    pub(crate) taxon: Option<String>,
    pub(crate) radius: Option<String>,
    pub(crate) origin_type: Option<String>,
}

impl Named {
    /// Поле флага `flag`; чужой флаг — `None`.
    pub(crate) fn slot(&mut self, flag: &str) -> Option<&mut Option<String>> {
        match flag {
            "--slice" => Some(&mut self.slice),
            "--title" => Some(&mut self.title),
            "--outcome" => Some(&mut self.outcome),
            "--taxon" => Some(&mut self.taxon),
            "--radius" => Some(&mut self.radius),
            "--origin" => Some(&mut self.origin_type),
            _ => None,
        }
    }

    /// Обязательный флаг назван.
    pub(crate) fn given(&self, flag: &str) -> bool {
        match flag {
            "--slice" => self.slice.is_some(),
            "--title" => self.title.is_some(),
            "--outcome" => self.outcome.is_some(),
            "--taxon" => self.taxon.is_some(),
            "--radius" => self.radius.is_some(),
            "--origin" => self.origin_type.is_some(),
            _ => false,
        }
    }
}

/// Дополнительные аргументы происхождения, общие для всех вариантов.
#[derive(Default)]
pub(crate) struct OriginArgs {
    pub(crate) adr: Option<String>,
    pub(crate) rfc: Option<String>,
    pub(crate) limitation: Option<String>,
    pub(crate) obligation: Option<String>,
    pub(crate) question: Option<String>,
    pub(crate) produces: Option<String>,
    pub(crate) timebox: Option<String>,
    pub(crate) superseded: Option<String>,
    pub(crate) justification: Option<String>,
    pub(crate) violated: Option<String>,
    pub(crate) intake: Option<String>,
}

impl OriginArgs {
    /// Поле флага происхождения `flag`; чужой флаг — `None`.
    pub(crate) fn slot(&mut self, flag: &str) -> Option<&mut Option<String>> {
        match flag {
            "--adr" => Some(&mut self.adr),
            "--rfc" => Some(&mut self.rfc),
            "--limitation" => Some(&mut self.limitation),
            "--obligation" => Some(&mut self.obligation),
            "--question" => Some(&mut self.question),
            "--produces" => Some(&mut self.produces),
            "--timebox" => Some(&mut self.timebox),
            "--superseded" => Some(&mut self.superseded),
            "--justification" => Some(&mut self.justification),
            "--violated" => Some(&mut self.violated),
            "--intake" => Some(&mut self.intake),
            _ => None,
        }
    }

    /// Флаг происхождения назван; пустой текст `--violated` не назван.
    pub(crate) fn given(&self, flag: &str) -> bool {
        let named = |value: &Option<String>| value.is_some();
        match flag {
            "--adr" => named(&self.adr),
            "--rfc" => named(&self.rfc),
            "--limitation" => named(&self.limitation),
            "--obligation" => named(&self.obligation),
            "--question" => named(&self.question),
            "--produces" => named(&self.produces),
            "--timebox" => named(&self.timebox),
            "--superseded" => named(&self.superseded),
            "--justification" => named(&self.justification),
            "--violated" => self
                .violated
                .as_deref()
                .is_some_and(|text| !text.trim().is_empty()),
            "--intake" => named(&self.intake),
            _ => false,
        }
    }
}

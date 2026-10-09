//! Меры правил и их параметры в формате проекции `dacc.rules` (§2, §4).

/// Что измеряет правило. `Copy` и конструируется в `const`-контексте записей реестра.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// Production-строки файла не выше `limit`; тестовый файл целиком — не выше `test_limit`.
    FileLines {
        /// Предел production-строк обычного файла.
        limit: usize,
        /// Предел всех строк тестового файла.
        test_limit: usize,
    },
    /// Нет файлов `mod.rs`.
    NoModRs,
    /// Нет файлов-частей `part_<буква>.rs`.
    NoPartFiles,
    /// В production-файле нет инлайнового тестового модуля `#[cfg(test)] mod x { … }`.
    TestLocality,
    /// В корне крейта не больше `max` объявлений `pub mod`.
    PubModCount {
        /// Наибольшее допустимое число объявлений.
        max: usize,
    },
}

impl Measure {
    /// Имя меры в проекции: `file-lines`, `no-mod-rs`, `no-part-files`, `test-locality`,
    /// `pub-mod-count`.
    pub const fn kind(&self) -> &'static str {
        match self {
            Measure::FileLines { .. } => "file-lines",
            Measure::NoModRs => "no-mod-rs",
            Measure::NoPartFiles => "no-part-files",
            Measure::TestLocality => "test-locality",
            Measure::PubModCount { .. } => "pub-mod-count",
        }
    }

    /// Параметры в формате проекции: `limit=500,test_limit=1000`, `max=22`; у мер без
    /// параметров — пустая строка.
    pub fn params(&self) -> String {
        match self {
            Measure::FileLines { limit, test_limit } => {
                format!("limit={limit},test_limit={test_limit}")
            }
            Measure::PubModCount { max } => format!("max={max}"),
            Measure::NoModRs | Measure::NoPartFiles | Measure::TestLocality => String::new(),
        }
    }

    /// Разбор имени меры и её параметров. Строго: неизвестное имя, неизвестный, повторный или
    /// пропущенный ключ, нецифровое значение и лишние параметры — ошибка.
    pub fn parse(kind: &str, params: &str) -> Result<Measure, String> {
        match kind {
            "file-lines" => {
                let v = parse_params(params, &["limit", "test_limit"])?;
                Ok(Measure::FileLines {
                    limit: v[0],
                    test_limit: v[1],
                })
            }
            "pub-mod-count" => Ok(Measure::PubModCount {
                max: parse_params(params, &["max"])?[0],
            }),
            "no-mod-rs" => no_params(params).map(|()| Measure::NoModRs),
            "no-part-files" => no_params(params).map(|()| Measure::NoPartFiles),
            "test-locality" => no_params(params).map(|()| Measure::TestLocality),
            other => Err(format!("unknown measure `{other}`")),
        }
    }
}

fn no_params(params: &str) -> Result<(), String> {
    if params.is_empty() {
        Ok(())
    } else {
        Err(format!("unexpected parameters `{params}`"))
    }
}

/// Значения параметров в порядке `keys`; порядок в тексте любой, но канонический вывод — как в
/// `keys`.
fn parse_params(params: &str, keys: &[&str]) -> Result<Vec<usize>, String> {
    let mut values: Vec<Option<usize>> = vec![None; keys.len()];
    for part in params.split(',') {
        let (key, value) = part
            .split_once('=')
            .ok_or_else(|| format!("parameter `{part}` is not `key=value`"))?;
        let slot = keys
            .iter()
            .position(|k| *k == key)
            .ok_or_else(|| format!("unknown parameter `{key}`"))?;
        if values[slot].is_some() {
            return Err(format!("duplicate parameter `{key}`"));
        }
        values[slot] = Some(parse_number(key, value)?);
    }
    keys.iter()
        .zip(values)
        .map(|(key, value)| value.ok_or_else(|| format!("missing parameter `{key}`")))
        .collect()
}

/// Каноническое десятичное число: только цифры, без ведущих нулей (кроме самого `0`).
pub(crate) fn parse_number(what: &str, text: &str) -> Result<usize, String> {
    let canonical = !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit())
        && (text == "0" || !text.starts_with('0'));
    if !canonical {
        return Err(format!("`{what}` is not a canonical number: `{text}`"));
    }
    text.parse()
        .map_err(|_| format!("`{what}` is out of range: `{text}`"))
}

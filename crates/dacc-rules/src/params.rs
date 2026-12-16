//! Параметры меры в проекции `dacc.rules`: типы значений, схема мер и экранирование (§4).
//!
//! Третье поле строки `dacc.rules` — `ключ=значение` через запятую. Ключ и порядок ключей
//! задаёт схема меры; в тексте порядок любой, при выводе — порядок схемы. У значения пять
//! типов, и они общие для всех мер, нынешних и будущих:
//!
//! | тип | запись | пример |
//! |---|---|---|
//! | [`Ty::Num`] | каноническое десятичное число, предел | `limit=500` |
//! | [`Ty::Count`] | каноническое десятичное число, ноль — значение | `window=0` |
//! | [`Ty::Flag`] | `true` или `false` | `production_only=true` |
//! | [`Ty::Text`] | текст с экранированием | `pattern=std::env::var` |
//! | [`Ty::List`] | элементы через `;`, каждый с экранированием | `scope=src/**;!src/gen/**` |
//!
//! Экранирование — обратная косая черта: `\\`, `\t`, `\n`, `\r`, `\,` и `\;`. Вывод экранирует
//! в тексте и в элементах списка эти шесть символов, поэтому строка проекции всегда остаётся
//! одной строкой TSV, а запятая или точка с запятой внутри значения не разрывает параметры.
//! Любое другое сочетание с `\` — ошибка. Пустой список — пустое значение (`scope=`). Знак `|` в
//! проекции ничего не значит: варианты шаблона (`pattern=.unwrap( | .expect(`) пишутся как есть, а
//! знак кода `\|` шаблона удваивает черту, как любая `\` в тексте (`pattern=a \\|\\| b`).
//!
//! Старые проекции читаются без изменений: у числовых мер значения те же, и без `\` в них нет
//! ничего, что разбор понял бы иначе. Проекция с мерой, которой читатель не знает, отвергается
//! как неизвестная мера — отказ закрыт, а не молчаливое пропускание проверки.

/// Тип значения параметра.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    /// Каноническое десятичное число — предел. Больше значит мягче: рост — ручка ослабления.
    /// Запись реестра с нулевым пределом отвергается: нулевой предел ничего не выражает.
    Num,
    /// Каноническое десятичное число, у которого ноль — значение (`window=0` — только строки
    /// вхождения). Запись текста та же, что у [`Ty::Num`]; запись реестра ноль принимает. Что в
    /// изменении числа мягче, говорит сама мера.
    Count,
    /// `true` или `false`.
    Flag,
    /// Текст.
    Text,
    /// Список текстов.
    List,
}

/// Параметр меры: имя ключа и тип.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParamDef {
    /// Ключ в проекции.
    pub name: &'static str,
    /// Тип значения.
    pub ty: Ty,
}

const fn param(name: &'static str, ty: Ty) -> ParamDef {
    ParamDef { name, ty }
}

/// Описание одной меры: вариант `Measure`, имя в проекции и параметры в каноническом порядке.
/// Скан реестра, разбор и вывод проекции читают одну и ту же схему.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeasureSchema {
    /// Имя варианта `Measure` в записи `rule!`.
    pub variant: &'static str,
    /// Имя меры в проекции.
    pub kind: &'static str,
    /// Параметры в каноническом порядке.
    pub params: &'static [ParamDef],
}

pub(crate) const FILE_LINES: MeasureSchema = MeasureSchema {
    variant: "FileLines",
    kind: "file-lines",
    params: &[param("limit", Ty::Num), param("test_limit", Ty::Num)],
};
pub(crate) const NO_MOD_RS: MeasureSchema = MeasureSchema {
    variant: "NoModRs",
    kind: "no-mod-rs",
    params: &[],
};
pub(crate) const NO_PART_FILES: MeasureSchema = MeasureSchema {
    variant: "NoPartFiles",
    kind: "no-part-files",
    params: &[],
};
pub(crate) const TEST_LOCALITY: MeasureSchema = MeasureSchema {
    variant: "TestLocality",
    kind: "test-locality",
    params: &[],
};
pub(crate) const PUB_MOD_COUNT: MeasureSchema = MeasureSchema {
    variant: "PubModCount",
    kind: "pub-mod-count",
    params: &[param("max", Ty::Num)],
};
pub(crate) const FORBIDDEN_PATTERN: MeasureSchema = MeasureSchema {
    variant: "ForbiddenPattern",
    kind: "forbidden-pattern",
    params: &[
        param("pattern", Ty::Text),
        param("scope", Ty::List),
        param("production_only", Ty::Flag),
    ],
};

pub(crate) const MARKER_NEAR: MeasureSchema = MeasureSchema {
    variant: "MarkerNear",
    kind: "marker-near",
    params: &[
        param("pattern", Ty::Text),
        param("marker", Ty::Text),
        param("window", Ty::Count),
        param("scope", Ty::List),
        param("production_only", Ty::Flag),
    ],
};

pub(crate) const REQUIRED_ATTR: MeasureSchema = MeasureSchema {
    variant: "RequiredAttr",
    kind: "required-attr",
    params: &[param("attr", Ty::Text)],
};

/// Режим — текст из двух допустимых значений (`inventory.rs`), а не новый тип параметра: схема
/// остаётся прежней, и негодное значение отказывает разбор меры с именем параметра.
pub(crate) const PATTERN_INVENTORY: MeasureSchema = MeasureSchema {
    variant: "PatternInventory",
    kind: "pattern-inventory",
    params: &[
        param("pattern", Ty::Text),
        param("scope", Ty::List),
        param("production_only", Ty::Flag),
        param("mode", Ty::Text),
    ],
};

pub(crate) const LINTS_INHERITED: MeasureSchema = MeasureSchema {
    variant: "LintsInherited",
    kind: "lints-inherited",
    params: &[],
};

pub(crate) const BANNED_EDGES: MeasureSchema = MeasureSchema {
    variant: "BannedEdges",
    kind: "banned-edges",
    params: &[
        param("from", Ty::Text),
        param("to", Ty::Text),
        param("kinds", Ty::List),
        param("reason", Ty::Text),
    ],
};

pub(crate) const ACYCLIC: MeasureSchema = MeasureSchema {
    variant: "Acyclic",
    kind: "acyclic",
    params: &[param("kinds", Ty::List)],
};

pub(crate) const BUILD_SCRIPTS: MeasureSchema = MeasureSchema {
    variant: "BuildScripts",
    kind: "build-scripts",
    params: &[param("allowed", Ty::List)],
};

/// Размер файла в байтах целиком; предел один на файл. Область и члены — охват правила, а не
/// параметр меры (`reach.rs`).
pub(crate) const FILE_BYTES: MeasureSchema = MeasureSchema {
    variant: "FileBytes",
    kind: "file-bytes",
    params: &[param("limit", Ty::Num)],
};

/// Файл `part_<цифры>.rs`. Параметров нет: разрешённые каталоги — исключения области правила
/// (`reach.rs`), а не перечень в мере.
pub(crate) const NO_NUMBERED_PARTS: MeasureSchema = MeasureSchema {
    variant: "NoNumberedParts",
    kind: "no-numbered-parts",
    params: &[],
};

/// Все меры. Новая мера добавляется строкой здесь, вариантом `MeasureOf` и ветками проверки.
pub const SCHEMA: &[MeasureSchema] = &[
    FILE_LINES,
    NO_MOD_RS,
    NO_PART_FILES,
    TEST_LOCALITY,
    PUB_MOD_COUNT,
    FORBIDDEN_PATTERN,
    MARKER_NEAR,
    REQUIRED_ATTR,
    PATTERN_INVENTORY,
    LINTS_INHERITED,
    BANNED_EDGES,
    ACYCLIC,
    BUILD_SCRIPTS,
    FILE_BYTES,
    NO_NUMBERED_PARTS,
];

/// Значение параметра.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Число.
    Num(usize),
    /// Флаг.
    Flag(bool),
    /// Текст.
    Text(String),
    /// Список текстов.
    List(Vec<String>),
}

impl MeasureSchema {
    /// Схема по имени варианта `Measure` в записи `rule!`.
    #[must_use]
    pub fn by_variant(variant: &str) -> Option<&'static MeasureSchema> {
        SCHEMA.iter().find(|schema| schema.variant == variant)
    }

    /// Схема по имени меры в проекции.
    #[must_use]
    pub fn by_kind(kind: &str) -> Option<&'static MeasureSchema> {
        SCHEMA.iter().find(|schema| schema.kind == kind)
    }

    /// Параметры в формате проекции: значения в порядке схемы, `ключ=значение` через запятую; у
    /// меры без параметров — пустая строка. Вывод не проверяет типы: текст проверяет разбор меры.
    #[must_use]
    pub fn render(&self, values: &[Value]) -> String {
        let parts: Vec<String> = self
            .params
            .iter()
            .zip(values)
            .map(|(def, value)| format!("{}={}", def.name, render_value(value)))
            .collect();
        parts.join(",")
    }

    /// Строгий разбор параметров: значения в порядке схемы.
    ///
    /// # Errors
    ///
    /// Ключ неизвестный, повторный или пропущенный; значение не своего типа или с неверным
    /// экранированием; параметры лишние.
    pub fn parse(&self, text: &str) -> Result<Vec<Value>, String> {
        if self.params.is_empty() {
            return if text.is_empty() {
                Ok(Vec::new())
            } else {
                Err(format!("unexpected parameters `{text}`"))
            };
        }
        let mut slots: Vec<Option<Value>> = vec![None; self.params.len()];
        for part in split_unescaped(text, ',') {
            let (key, raw) = part
                .split_once('=')
                .ok_or_else(|| format!("parameter `{part}` is not `key=value`"))?;
            let slot = self
                .params
                .iter()
                .position(|def| def.name == key)
                .ok_or_else(|| format!("unknown parameter `{key}`"))?;
            if slots[slot].is_some() {
                return Err(format!("duplicate parameter `{key}`"));
            }
            slots[slot] = Some(parse_value(self.params[slot].ty, key, raw)?);
        }
        self.params
            .iter()
            .zip(slots)
            .map(|(def, value)| value.ok_or_else(|| format!("missing parameter `{}`", def.name)))
            .collect()
    }
}

/// Список текстов в записи значения: элементы через `;`, каждый с экранированием.
pub(crate) fn render_list(items: &[String]) -> String {
    render_value(&Value::List(items.to_vec()))
}

/// Обратное к [`render_list`] для ключа `key`; пустой список — пустое значение.
pub(crate) fn parse_list(key: &str, raw: &str) -> Result<Vec<String>, String> {
    match parse_value(Ty::List, key, raw)? {
        Value::List(items) => Ok(items),
        Value::Num(_) | Value::Flag(_) | Value::Text(_) => Err(format!("`{key}` is not a list")),
    }
}

/// Части текста между запятыми, не экранированными обратной косой чертой.
pub(crate) fn split_params(text: &str) -> Vec<&str> {
    split_unescaped(text, ',')
}

fn render_value(value: &Value) -> String {
    match value {
        Value::Num(n) => n.to_string(),
        Value::Flag(flag) => flag.to_string(),
        Value::Text(text) => escape(text),
        Value::List(items) => items
            .iter()
            .map(|item| escape(item))
            .collect::<Vec<_>>()
            .join(";"),
    }
}

fn parse_value(ty: Ty, key: &str, raw: &str) -> Result<Value, String> {
    match ty {
        Ty::Num | Ty::Count => parse_number(key, raw).map(Value::Num),
        Ty::Flag => match raw {
            "true" => Ok(Value::Flag(true)),
            "false" => Ok(Value::Flag(false)),
            _ => Err(format!("`{key}` is not `true` or `false`: `{raw}`")),
        },
        Ty::Text => unescape(raw).map(Value::Text),
        Ty::List => {
            if raw.is_empty() {
                return Ok(Value::List(Vec::new()));
            }
            let mut items = Vec::new();
            for item in split_unescaped(raw, ';') {
                if item.is_empty() {
                    return Err(format!("`{key}` has an empty element: `{raw}`"));
                }
                items.push(unescape(item)?);
            }
            Ok(Value::List(items))
        }
    }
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

/// Экранирование текста значения: шесть символов, которые рвут строку или параметры.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            ',' => out.push_str("\\,"),
            ';' => out.push_str("\\;"),
            _ => out.push(c),
        }
    }
    out
}

/// Обратное к [`escape`]; неизвестное сочетание с `\` и одиночная `\` в конце — ошибка.
fn unescape(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        out.push(match chars.next() {
            Some('\\') => '\\',
            Some('t') => '\t',
            Some('n') => '\n',
            Some('r') => '\r',
            Some(',') => ',',
            Some(';') => ';',
            Some(other) => return Err(format!("unknown escape `\\{other}` in `{text}`")),
            None => return Err(format!("dangling `\\` at the end of `{text}`")),
        });
    }
    Ok(out)
}

/// Части текста между разделителями `sep`, не экранированными обратной косой чертой.
fn split_unescaped(text: &str, sep: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut escaped) = (0, false);
    for (index, c) in text.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == sep {
            parts.push(&text[start..index]);
            start = index + c.len_utf8();
        }
    }
    parts.push(&text[start..]);
    parts
}

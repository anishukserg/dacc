//! Меры, которые судят файлы по токенам, и то, что у них общее (решение 68): область,
//! `production_only`, строки нарушений в сообщении.
//!
//! [`Judge`] — разобранная мера такого рода, разобранная один раз на правило, а не на файл. Мера
//! файла у каждого судьи — число нарушений (вхождений), поэтому известный долг записывается
//! числом и подчиняется одному храповику (`check.rs`). Новая мера с шаблоном добавляет вариант
//! сюда и модуль рядом с `forbidden.rs` и `marker.rs`. `RequiredAttr` судит единственный файл,
//! корень, а не файлы области, но тем же способом: нарушений ноль или одно. `PatternInventory`
//! находит вхождения тем же судьёй, что `ForbiddenPattern`, но числа файлов сверяет не храповиком
//! долга, а закреплениями (`inventory.rs`), поэтому описания нарушения у него нет.

use crate::attr::Attr;
use crate::forbidden::Forbidden;
use crate::glob::Scope;
use crate::inventory::Inventory;
use crate::marker::Marker;
use crate::measure::MeasureBuf;
use crate::scan::Parsed;

/// Сколько номеров строк называет сообщение, прежде чем свернуть остаток.
const NAMED_LINES: usize = 10;

/// Область меры и ограничение тестовым кодом: какие файлы мера смотрит.
pub(crate) struct Scoped {
    scope: Scope,
    production_only: bool,
}

impl Scoped {
    pub(crate) fn new(scope: &[String], production_only: bool) -> Result<Scoped, String> {
        Ok(Scoped {
            scope: Scope::parse(scope)?,
            production_only,
        })
    }

    /// Не искать в тестовом коде.
    pub(crate) fn production_only(&self) -> bool {
        self.production_only
    }

    /// Мера смотрит файл `rel` (от каталога крейта): он в области и не тестовый при
    /// `production_only`.
    pub(crate) fn sees(&self, rel: &str, test_path: bool, file: &Parsed<'_>) -> bool {
        self.scope.contains(rel)
            && !(self.production_only && (test_path || file.analysis.whole_file_test))
    }
}

/// «line 3», «lines 2, 5» и «lines 2, …, 11, and 2 more»: строки нарушений в сообщении.
pub(crate) fn lines_phrase(lines: &[usize]) -> String {
    let named: Vec<String> = lines
        .iter()
        .take(NAMED_LINES)
        .map(usize::to_string)
        .collect();
    let more = lines.len().saturating_sub(NAMED_LINES);
    let (noun, tail) = (
        if lines.len() == 1 { "line" } else { "lines" },
        if more > 0 {
            format!(", and {more} more")
        } else {
            String::new()
        },
    );
    format!("{noun} {}{tail}", named.join(", "))
}

/// Разобранная мера, которая судит вхождения шаблона.
pub(crate) enum Judge {
    Forbidden(Forbidden),
    Marker(Marker),
    Attr(Attr),
    Inventory(Inventory),
}

impl Judge {
    /// `Ok(None)` — мера не судит файлы по токенам; ошибка — параметры не разбираются (правило,
    /// собранное руками, а не разбором проекции). `root` — корневой файл крейта от его каталога:
    /// его судит `RequiredAttr`.
    pub(crate) fn compile(measure: &MeasureBuf, root: &str) -> Result<Option<Judge>, String> {
        if let Some(judge) = Forbidden::compile(measure)? {
            return Ok(Some(Judge::Forbidden(judge)));
        }
        if let Some(judge) = Marker::compile(measure)? {
            return Ok(Some(Judge::Marker(judge)));
        }
        if let Some(judge) = Inventory::compile(measure)? {
            return Ok(Some(Judge::Inventory(judge)));
        }
        Ok(Attr::compile(measure, root)?.map(Judge::Attr))
    }

    /// Корневой файл, который судья обязан увидеть среди просканированных; `None` — судья смотрит
    /// файлы области, а не корень.
    pub(crate) fn required_root(&self) -> Option<&str> {
        match self {
            Judge::Attr(judge) => Some(judge.root()),
            Judge::Forbidden(_) | Judge::Marker(_) | Judge::Inventory(_) => None,
        }
    }

    /// Строки нарушений в файле `rel` (от каталога крейта). `None` — правило файл не смотрит:
    /// он вне области либо тестовый при `production_only`. `Some(пусто)` — смотрит, нарушений нет.
    pub(crate) fn hits(&self, rel: &str, test_path: bool, file: &Parsed<'_>) -> Option<Vec<usize>> {
        match self {
            Judge::Forbidden(judge) => judge.hits(rel, test_path, file),
            Judge::Marker(judge) => judge.hits(rel, test_path, file),
            Judge::Attr(judge) => judge.hits(rel, file),
            Judge::Inventory(judge) => judge.hits(rel, test_path, file),
        }
    }

    /// Описание нарушения для вердикта: шаблон и строки. `None` — судья не описывает нарушение
    /// одного файла: инвентарь сверяет число с закреплением и называет оба числа сам.
    pub(crate) fn describe(&self, lines: &[usize]) -> Option<String> {
        match self {
            Judge::Forbidden(judge) => Some(judge.describe(lines)),
            Judge::Marker(judge) => Some(judge.describe(lines)),
            Judge::Attr(judge) => Some(judge.describe()),
            Judge::Inventory(_) => None,
        }
    }
}

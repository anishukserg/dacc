//! Права записи допуска: один разбор поля `rights` (работа w-grant-landed-by-work, находка 15
//! ревью v-grant-landed-by-work). Права в силе (`access::admission`) и ручки выдачи
//! (`loosening::admission`) читают запись этой функцией: что одно считает правом, то же считает
//! и другое. Два разбора расходились в пробелах, и коммит, который только ставил пробел, вводил
//! право в силу без ручки, которую судит приземление.

use crate::record::field_text;

/// Права записи `Rights`, каждое — отдельная ручка выдачи.
pub(crate) const RIGHTS: [&str; 4] = ["authorship", "landing", "irreversible", "loosen"];

/// Права, которые запись выдаёт: поле `rights` содержит `<право>: true`. Комментарии в тексте
/// записи не читаются (`record::record_fields`), пробельные символы между словами не в счёт: поле
/// делится по `{`, `,` и `}`, и право названо, только если его часть равна `<право>:true` целиком.
/// Запись без читаемого поля прав не выдаёт ничего.
pub(crate) fn held(record: &str) -> Vec<&'static str> {
    let rights = field_text(record, "rights").unwrap_or_default();
    let flat: String = rights.chars().filter(|c| !c.is_whitespace()).collect();
    let fields: Vec<&str> = flat.split(['{', ',', '}']).collect();
    RIGHTS
        .into_iter()
        .filter(|name| fields.contains(&format!("{name}:true").as_str()))
        .collect()
}

/// Запись выдаёт право `name`.
pub(crate) fn holds(record: &str, name: &str) -> bool {
    held(record).contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Права читаются по имени и значению, а не по тексту комментария.
    #[test]
    fn rights_are_read_by_name_and_value() {
        let record = "admission!(\"a\",\n rights: Rights {\n authorship: true,\n landing : false,\n irreversible:true,\n // loosen: true\n loosen: false,\n },\n);";
        assert_eq!(held(record), vec!["authorship", "irreversible"]);
        assert!(held("admission!(\"a\")").is_empty());
    }

    /// Пробелы вокруг двоеточия, перевод строки и табуляция не меняют права: ручка выдачи и право
    /// в силе читают одно и то же.
    #[test]
    fn spacing_does_not_change_the_right() {
        for spelled in [
            "loosen: true",
            "loosen:true",
            "loosen : true",
            "loosen :true",
            "loosen:\n true",
            "loosen\t:\ttrue",
        ] {
            let record = format!("admission!(\"a\", rights: Rights {{ {spelled} }},);");
            assert!(holds(&record, "loosen"), "{spelled}");
            assert!(!holds(&record, "landing"), "{spelled}");
        }
    }

    /// Право названо целой частью поля: имя с приставкой и значение, которое не `true`, права не
    /// выдают.
    #[test]
    fn only_a_whole_name_with_the_value_true_is_a_right() {
        for spelled in [
            "not_loosen: true",
            "loosen: false",
            "loosen: true && false",
            "loosen: truer",
            "loosen_true",
        ] {
            let record = format!("admission!(\"a\", rights: Rights {{ {spelled} }},);");
            assert!(!holds(&record, "loosen"), "{spelled}");
        }
    }
}

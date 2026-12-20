//! Запись ограничения `limitation!` слоя `layer` (`dacc_work` или фасад `dacc`) для тестов
//! (работа w-divergence-landing): `section` — текст после заголовка как есть, например
//! `;\n    status: LimitationStatus::Live`.

pub(crate) fn limitation_in(layer: &str, slug: &str, title: &str, section: &str) -> String {
    format!(
        "{layer}::limitation!({slug:?},\n    title: NonEmptyStr::new({title:?}),\n    \
         violated: NonEmptyStr::new(\"Расхождение\"){section}\n);\n"
    )
}

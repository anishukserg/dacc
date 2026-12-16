//! Атаки контрактов слоя знания: каждая пара — атака `compile_fail` с кодом
//! ошибки и позитивный контроль той же формы (решение 41). Разметка стоит на
//! самих записях: гарантия и инвариант ссылаются на атаку путём к константе,
//! и удаление атаки ломает ссылку обычной ошибкой компилятора.

/// Атака контракта «ломающее решение без инструкций миграции невыразимо»:
/// вариант `Breaking::Yes` без `migration` не набирается.
///
/// ```compile_fail,E0063
/// fn attack() -> dacc_knowledge::Breaking {
///     dacc_knowledge::Breaking::Yes {}
/// }
/// ```
#[dacc_derive::doc_anchor(id = "attack-breaking-without-migration")]
#[derive(Debug)]
pub struct AttackBreakingWithoutMigration;

/// Позитивный контроль: ломающее решение с инструкциями миграции набирается.
///
/// ```
/// fn control() -> dacc_knowledge::Breaking {
///     dacc_knowledge::Breaking::Yes {
///         migration: dacc_core::nonempty_str!["перекодировать страницы"],
///     }
/// }
/// assert!(control().is_breaking());
/// ```
#[dacc_derive::doc_anchor(id = "control-breaking-with-migration")]
#[derive(Debug)]
pub struct ControlBreakingWithMigration;

/// Атака контракта «термин глоссария указывает на существующий тип»:
/// путь к необъявленному значению оси не резолвится.
///
/// ```compile_fail,E0425
/// dacc_core::declare_taxonomy! { Subsystem => [Storage] }
/// fn attack() -> bool {
///     dacc_core::taxon!(Subsystem, Missing).as_str() == "Storage"
/// }
/// ```
#[dacc_derive::doc_anchor(id = "attack-taxon-missing")]
#[derive(Debug)]
pub struct AttackTaxonMissing;

/// Позитивный контроль: путь к объявленному значению оси резолвится.
///
/// ```
/// dacc_core::declare_taxonomy! { Subsystem => [Storage] }
/// fn control() -> bool {
///     dacc_core::taxon!(Subsystem, Storage).as_str() == "Storage"
/// }
/// assert!(control());
/// ```
#[dacc_derive::doc_anchor(id = "control-taxon-live")]
#[derive(Debug)]
pub struct ControlTaxonLive;

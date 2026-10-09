//! Атаки контрактов реестра: связь документа с кодом и происхождения работы
//! с решением (решение 41). Разметка стоит на самих записях: гарантия и
//! инвариант ссылаются на атаку путём к константе, и удаление атаки ломает
//! ссылку обычной ошибкой компилятора.

/// Атака контракта «документ не отрывается от кода молча»: ссылка на
/// несуществующую константу не собирается.
///
/// Доказывает только это: имя `no_such_anchor` не существовало никогда, и
/// ошибка E0425 — свойство компилятора, а не скана. Что скан убирает константу
/// удалённой разметки в том же инкрементальном цикле, доказывает не этот
/// doctest, а интеграционный тест `anchor_rerun_enforced`
/// (`crates/dacc-scan/tests/anchor_rerun.rs`): он собирает фикстуру-реестр
/// дважды, между сборками удаляет размеченный код и требует падения второй
/// сборки на пропавшей константе.
///
/// ```compile_fail,E0425
/// let _ = dacc_doc::anchor::no_such_anchor;
/// ```
#[dacc_derive::doc_anchor(id = "attack-reference-deleted")]
pub struct AttackReferenceDeleted;

/// Позитивный контроль: ссылка на живую разметку собирается и несёт свой id.
///
/// ```
/// let anchor = dacc_doc::anchor::attack_reference_deleted;
/// assert_eq!(anchor.as_str(), "attack-reference-deleted");
/// ```
#[dacc_derive::doc_anchor(id = "control-reference-live")]
pub struct ControlReferenceLive;

/// Атака контракта «работа ссылается на существующее решение»: происхождение
/// с константой несуществующего решения не собирается.
///
/// ```compile_fail,E0425
/// let _ = dacc_work::WorkOrigin::Decision(dacc_doc::adr::no_such_decision);
/// ```
#[dacc_derive::doc_anchor(id = "attack-task-reference-deleted")]
pub struct AttackTaskReferenceDeleted;

/// Позитивный контроль: происхождение с константой существующего решения
/// собирается.
///
/// ```
/// let _ = dacc_work::WorkOrigin::Decision(dacc_doc::adr::adr_2026_001);
/// ```
#[dacc_derive::doc_anchor(id = "control-task-reference-live")]
pub struct ControlTaskReferenceLive;

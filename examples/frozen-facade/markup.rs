//! Разметка кода образца через фасад: якоря, на которые ссылаются гарантия, инвариант и
//! решение, и маркер решения, которое управляет кодом.

/// Атака образца.
#[dacc::doc_anchor(id = "facade-attack")]
#[derive(Debug)]
pub struct FacadeAttack;

/// Контроль образца.
#[dacc::doc_anchor(id = "facade-control")]
#[derive(Debug)]
pub struct FacadeControl;

/// Код, которым управляет решение образца.
#[dacc::governed_by("adr-2026-001")]
#[derive(Debug)]
pub struct FacadeGoverned;

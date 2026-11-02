//! Разметка кода образца: якоря, на которые ссылаются гарантия, инварианты и
//! решение.

/// Атака образца.
#[dacc_derive::doc_anchor(id = "frozen-attack")]
#[derive(Debug)]
pub struct FrozenAttack;

/// Контроль образца.
#[dacc_derive::doc_anchor(id = "frozen-control")]
#[derive(Debug)]
pub struct FrozenControl;

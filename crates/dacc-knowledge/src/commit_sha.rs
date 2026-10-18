//! Хэш коммита в записи проверки (ADR-2026-066, работа w-review-binds-tree).
//!
//! Запись `review!` называет коммит, который читал проверяющий; приземление
//! сверяет дерево этого коммита с приземляемым. Форма хэша проверяется при
//! сборке, а существование коммита и совпадение деревьев — при приземлении:
//! коммит нельзя узнать до того, как он создан, и сборка реестра не читает git.

/// Хэш коммита: от 7 до 40 строчных шестнадцатеричных знаков (как печатает
/// `git rev-parse --short` и `git rev-parse`).
///
/// Нешестнадцатеричный знак, заглавная буква, слишком короткий и слишком
/// длинный хэш в `static` или `const` — ошибка компиляции (E0080): запись с
/// опечаткой вместо хэша не собирается. Атаки — [`crate::review_attacks`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommitSha(&'static str);

impl CommitSha {
    /// Самый короткий хэш: столько знаков печатает git по умолчанию.
    pub const SHORTEST: usize = 7;
    /// Самый длинный хэш: полный SHA-1.
    pub const LONGEST: usize = 40;

    /// Хэш; форма нарушена — паника, а в `static` или `const` — ошибка сборки.
    pub const fn new(sha: &'static str) -> Self {
        let bytes = sha.as_bytes();
        assert!(
            bytes.len() >= Self::SHORTEST && bytes.len() <= Self::LONGEST,
            "dacc: хэш коммита — от 7 до 40 знаков"
        );
        let mut i = 0;
        while i < bytes.len() {
            assert!(
                matches!(bytes[i], b'0'..=b'9' | b'a'..=b'f'),
                "dacc: хэш коммита — строчные шестнадцатеричные знаки 0-9 и a-f"
            );
            i += 1;
        }
        Self(sha)
    }

    pub const fn as_str(&self) -> &'static str {
        self.0
    }
}

//! Анти-вакуумные виды доказательства готовности события landed.

/// Анти-вакуумный вид доказательства готовности (работа w-evidence-kinds).
///
/// Вид несёт предмет — имя теста, проверки или находки. Вид без предмета
/// невыразим: в событии он не записывается и не разбирается, пустое значение
/// отвергается с именем поля.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proof {
    /// Тест или сценарий падал до починки — предмет именует его.
    RedBefore(String),
    /// Проверка ловит внесённые поломки — предмет именует проверку.
    MutationProof(String),
    /// Проверка нашла предмет: «ничего не найдено» не засчитывается успехом.
    AntiVacuum(String),
}

impl Proof {
    /// Ключ поля вида в событии.
    pub fn key(&self) -> &'static str {
        match self {
            Self::RedBefore(_) => "red_before",
            Self::MutationProof(_) => "mutation_proof",
            Self::AntiVacuum(_) => "anti_vacuum",
        }
    }

    /// Предмет вида.
    pub fn subject(&self) -> &str {
        match self {
            Self::RedBefore(subject) | Self::MutationProof(subject) | Self::AntiVacuum(subject) => {
                subject
            }
        }
    }
}

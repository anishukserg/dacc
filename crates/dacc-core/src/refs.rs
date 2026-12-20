//! Ссылочные типы. Ключевой механизм методологии: ссылка между документами —
//! не число и не строка, а **путь к константе**, порождённой сканом реестра.
//!
//! Следствие: опечатка, удаление документа или ссылка не того класса дают
//! `unresolved path` — обычную ошибку компилятора с подсказкой похожего имени.
//! Приём из решений 1 и 4.
//!
//! Поле каждой ссылки закрыто, значение порождает скан через `__from_scan`.
//! Запечатать конструктор полностью Rust не позволяет: константа порождается
//! в чужом крейте и обязана быть там конструируемой. Поэтому ручной вызов
//! `__from_scan` в тексте реестра отвергает сам скан (`dacc-scan`, сила
//! `BuildScript`); вне файлов реестра обход остаётся выразимым.
//!
//! Виды ссылок не смешиваются: ссылка на работу не принимается там, где
//! ждут ссылку на решение, хотя обе несут slug:
//!
//! ```compile_fail,E0308
//! let work = dacc_core::WorkRef::__from_scan("w-fix-x");
//! let _: dacc_core::AdrRef = work;
//! ```
//!
//! Контроль:
//!
//! ```
//! let work = dacc_core::WorkRef::__from_scan("w-fix-x");
//! let _: dacc_core::WorkRef = work;
//! ```

macro_rules! declare_ref {
    ($(#[$m:meta])* $name:ident($repr:ty), $example:literal) => {
        $(#[$m])*
        ///
        /// Атака E1 — подделка ссылки конструктором — не собирается:
        ///
        #[doc = concat!("```compile_fail,E0423\nlet _forged = dacc_core::", stringify!($name), "(", $example, ");\n```")]
        ///
        /// Позитивный контроль: тот же путь собирается через конструктор
        /// скана, иначе отрицательный тест выше мог бы пройти вакуумно.
        ///
        #[doc = concat!("```\nlet _ok = dacc_core::", stringify!($name), "::__from_scan(", $example, ");\n```")]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name($repr);

        impl $name {
            /// Только для кода, порождённого сканом. В тексте реестра вызов
            /// отвергается сканом как обход невыразимости.
            #[doc(hidden)]
            pub const fn __from_scan(value: $repr) -> Self {
                Self(value)
            }
        }
    };
}

declare_ref! {
    /// Ссылка на архитектурное решение. Константы порождаются сканом
    /// реестра решений; отсутствующее решение — не резолвится. Несёт slug
    /// из имени файла решения, а не порядковый номер.
    AdrRef(&'static str), "\"adr-2026-001\""
}

declare_ref! {
    /// Ссылка на доменную спецификацию. Несёт slug из имени файла.
    RfcRef(&'static str), "\"rfc-2026-001\""
}

declare_ref! {
    /// Ссылка на решение **в статусе «замещено»**. Отдельный тип, потому что
    /// константы порождаются только для замещённых решений: «удаление живого
    /// кода под видом уборки» невыразимо.
    SupersededRef(&'static str), "\"adr-2026-001\""
}

declare_ref! {
    /// Ссылка на разметку кода (`#[doc_anchor]`). Константы порождаются
    /// сканом исходников: удалили разметку — ссылка не собирается.
    ///
    /// Несёт идентификатор разметки, а не порядковый номер: номер сдвигался
    /// бы при каждой новой разметке и устаревал в журнале и индексе.
    AnchorId(&'static str), "\"plan-ir\""
}

declare_ref! {
    /// Ссылка на направление (Thrust). Несёт slug из имени файла, а не
    /// порядковый номер.
    ThrustRef(&'static str), "\"t-pilot\""
}

declare_ref! {
    /// Ссылка на срез (Slice). Несёт slug из имени файла, а не порядковый номер.
    SliceRef(&'static str), "\"s-versioning\""
}

declare_ref! {
    /// Ссылка на единицу работы (`WorkItem`). Несёт slug из имени файла, а не
    /// порядковый номер.
    WorkRef(&'static str), "\"w-fix-gitignore\""
}

declare_ref! {
    /// Ссылка на обязательство (Obligation). Несёт slug из имени файла, а не
    /// порядковый номер (решение 35).
    ObligationRef(&'static str), "\"o-fix-x\""
}

declare_ref! {
    /// Ссылка на ограничение (Limitation). Несёт slug из имени файла, а не
    /// порядковый номер.
    LimitationRef(&'static str), "\"l-fix-x\""
}

declare_ref! {
    /// Ссылка на инструкцию повышения версии (Upgrade). Несёт slug из имени
    /// файла, а не порядковый номер (решение 44).
    UpgradeRef(&'static str), "\"u-0-4-0-scan-journal\""
}

declare_ref! {
    /// Ссылка на инвариант (Invariant). Несёт slug из имени файла, а не
    /// порядковый номер (решение 45).
    InvariantRef(&'static str), "\"i0001\""
}

declare_ref! {
    /// Ссылка на независимое чтение (Review). Несёт slug из имени файла, а не
    /// порядковый номер (решение 46).
    ReviewRef(&'static str), "\"v0001\""
}

declare_ref! {
    /// Ссылка на запись гарантии (решение 41). Несёт slug из имени файла.
    GuaranteeRef(&'static str), "\"g-document-drift\""
}

declare_ref! {
    /// Ссылка на объявление уровня внедрения подсистемы. Несёт slug из имени
    /// файла, а не порядковый номер.
    LevelRef(&'static str), "\"level-cli\""
}

declare_ref! {
    /// Ссылка на профиль допуска исполнителя (срез s-executor-admission).
    /// Несёт slug из имени файла.
    AdmissionRef(&'static str), "\"a-maintainer\""
}

declare_ref! {
    /// Ссылка на член рабочего пространства (решение 56). Несёт имя пакета из
    /// снимка `workspace.tsv`, а не путь каталога: каталог переезжает, имя
    /// пакета — идентичность члена.
    MemberRef(&'static str), "\"dacc-cli\""
}

declare_ref! {
    /// Ссылка на запись компонента (решение 56). Несёт slug из имени файла
    /// (`c-dacc-cli`), а не имя члена: член назван полем записи.
    ComponentRef(&'static str), "\"c-dacc-cli\""
}

declare_ref! {
    /// Ссылка на правило о форме дерева (Rule). Несёт slug из имени файла.
    RuleRef(&'static str), "\"r-file-size\""
}

declare_ref! {
    /// Ссылка на входящую заявку intake! (решение 65). Несёт slug из имени
    /// файла (`i-pilot-watchlist`).
    IntakeRef(&'static str), "\"i-pilot-watchlist\""
}

declare_ref! {
    /// Ссылка на запись `third_party!` — стороннюю прямую зависимость
    /// (ADR-2026-082). Несёт slug из имени файла (`tp-chrono`).
    ThirdPartyRef(&'static str), "\"tp-chrono\""
}

/// Равны ли два среза байтов; в `const` `==` для срезов недоступен.
const fn same_bytes(mut a: &[u8], mut b: &[u8]) -> bool {
    while let ([x, rest_a @ ..], [y, rest_b @ ..]) = (a, b) {
        if *x != *y {
            return false;
        }
        a = rest_a;
        b = rest_b;
    }
    a.is_empty() && b.is_empty()
}

macro_rules! slug_ref {
    ($($name:ident),*) => {$(
        impl $name {
            /// Идентификатор документа: slug из имени файла.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                self.0
            }

            /// Побайтовое сравнение slug в `const`: `==` для `&str` нестабилен
            /// в константах, поэтому константные проверки сравнивают байты.
            #[must_use]
            pub const fn is(self, other: &str) -> bool {
                same_bytes(self.0.as_bytes(), other.as_bytes())
            }
        }
    )*};
}

slug_ref!(
    AdrRef,
    RfcRef,
    SupersededRef,
    ThrustRef,
    SliceRef,
    WorkRef,
    ObligationRef,
    LimitationRef,
    UpgradeRef,
    InvariantRef,
    ReviewRef,
    GuaranteeRef,
    LevelRef,
    AdmissionRef,
    MemberRef,
    ComponentRef,
    RuleRef,
    IntakeRef,
    ThirdPartyRef
);

impl AnchorId {
    /// Идентификатор разметки: slug, как он записан в `#[doc_anchor]`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }

    /// Та же разметка? Сравнение в `const`: `==` на ссылках не `const fn` (на
    /// 1.83 и до сих пор), поэтому идентификаторы сверяются по байтам.
    #[must_use]
    pub const fn same_as(self, other: AnchorId) -> bool {
        same_bytes(self.0.as_bytes(), other.0.as_bytes())
    }
}

declare_ref! {
    /// Ссылка на запись реестра долга продукта (решение 62). Несёт
    /// идентификатор из файла `debt_ids` продукта; константы порождает скан
    /// реестра, поэтому ссылка на несуществующий долг не компилируется.
    DebtRef(&'static str), "\"TD-2026-0859\""
}

impl DebtRef {
    /// Идентификатор долга, как он записан в файле продукта.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

/// Состояние записи реестра долга продукта.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DebtStatus {
    /// Долг открыт.
    Open,
    /// Долг закрыт: погашение им записи известного долга — ошибка сборки.
    Closed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debt_ref_keeps_its_id() {
        assert_eq!(DebtRef::__from_scan("TD-1").as_str(), "TD-1");
    }

    #[test]
    fn slug_refs_keep_their_id() {
        assert_eq!(AdrRef::__from_scan("adr-2026-001").as_str(), "adr-2026-001");
        assert_eq!(ThrustRef::__from_scan("t-pilot").as_str(), "t-pilot");
        assert_eq!(
            SliceRef::__from_scan("s-versioning").as_str(),
            "s-versioning"
        );
        assert_eq!(
            WorkRef::__from_scan("w-fix-gitignore").as_str(),
            "w-fix-gitignore"
        );
    }

    /// Каждая ссылка слоя плана и знания отдаёт свой slug: доступ единый.
    #[test]
    fn every_slug_ref_exposes_its_id() {
        assert_eq!(GuaranteeRef::__from_scan("g-a").as_str(), "g-a");
        assert_eq!(LevelRef::__from_scan("level-a").as_str(), "level-a");
        assert_eq!(AdmissionRef::__from_scan("a-a").as_str(), "a-a");
        assert!(AdmissionRef::__from_scan("a-a").is("a-a"));
        assert_eq!(MemberRef::__from_scan("dacc-cli").as_str(), "dacc-cli");
        assert_eq!(RuleRef::__from_scan("r-a").as_str(), "r-a");
    }

    #[test]
    fn anchors_compare_by_id_in_const() {
        const A: AnchorId = AnchorId::__from_scan("plan-ir");
        const {
            assert!(A.same_as(AnchorId::__from_scan("plan-ir")));
            assert!(!A.same_as(AnchorId::__from_scan("plan")));
            assert!(!A.same_as(AnchorId::__from_scan("plan-ix")));
        }
    }

    #[test]
    fn anchor_is_addressed_by_stable_id() {
        assert_eq!(AnchorId::__from_scan("plan-ir").as_str(), "plan-ir");
    }
}

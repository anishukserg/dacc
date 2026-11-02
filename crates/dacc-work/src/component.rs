//! Запись члена рабочего пространства (решение 56, работа w-component-record):
//! к какой подсистеме он относится, кто им владеет и как исполняется правило
//! продукта. Полноту покрытия судит скан реестра: член снимка `workspace.tsv`
//! без записи — ошибка сборки реестра с именем члена.

use crate::optional::ComponentOptional;
use dacc_core::{
    axis::{Subsystem, Team},
    MemberRef, NonEmptyStr, Taxon,
};

/// Как член исполняет правила продукта (решение 60).
#[derive(Debug)]
#[non_exhaustive]
pub enum RulesEntry {
    /// Член вызывает `check_crate!()` в корне крейта.
    Macro,
    /// Член не вызывает `check_crate!()`; исключение названо причиной.
    /// Калитка освобождает такого члена от проверки присутствия вызова.
    Exempt { reason: NonEmptyStr },
}

/// Компонент: член рабочего пространства, его подсистема, владелец и вход в
/// правила. Член — путь к константе модуля `workspace`, поэтому запись на
/// исчезнувшего члена не компилируется.
#[derive(Debug)]
pub struct Component {
    pub id: &'static str,
    pub member: MemberRef,
    pub subsystem: Taxon<Subsystem>,
    pub owner: Taxon<Team>,
    pub rules: RulesEntry,
    /// Необязательные поля: умолчание, пока запись не пишет секцию после `;`.
    pub optional: ComponentOptional,
}

/// Регистрация компонента. Файл обязан называться по slug-идентификатору
/// (`c-dacc-cli.rs`), а slug — первый аргумент. Поля `member`, `subsystem`,
/// `owner` и `rules` обязательны: компонент без подсистемы, владельца или входа
/// в правила невыразим. Необязательные поля, когда они появятся, пишутся после
/// `;`.
#[macro_export]
macro_rules! component {
    ($id:literal, $($field:ident : $value:expr),* $(,)? $(; $($opt:ident : $optv:expr),* $(,)?)?) => {
        /// Запись компонента этого файла.
        pub static COMPONENT: $crate::Component = $crate::Component {
            id: $id,
            $($field: $value,)*
            optional: $crate::__optional_section!($crate::ComponentOptional; $($($opt: $optv),*)?),
        };
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    mod taxonomy {
        dacc_core::declare_taxonomy! {
            Subsystem => [Scan],
            Team => [Core],
        }
    }

    /// Запись несёт все поля, а освобождение — непустую причину.
    #[test]
    fn a_component_carries_its_member_owner_and_rules_entry() {
        let component = Component {
            id: "c-dacc-scan",
            member: MemberRef::__from_scan("dacc-scan"),
            subsystem: taxonomy::Subsystem::Scan,
            owner: taxonomy::Team::Core,
            rules: RulesEntry::Exempt {
                reason: NonEmptyStr::new("check_crate!() is not wired yet"),
            },
            optional: ComponentOptional::NONE,
        };
        assert_eq!(component.member.as_str(), "dacc-scan");
        assert_eq!(component.subsystem.as_str(), "Scan");
        assert!(matches!(component.rules, RulesEntry::Exempt { .. }));
        assert!(!matches!(RulesEntry::Macro, RulesEntry::Exempt { .. }));
    }
}

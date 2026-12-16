//! Таксономия: продукт объявляет допустимые значения, `taxon!` резолвится
//! путём к константе — опечатка становится ошибкой компилятора.
//! Спецификация — RFC-0001.
//!
//! Ось — часть типа значения: `Taxon<axis::Subsystem>` и `Taxon<axis::Team>`
//! различны, поэтому значение одной оси не встаёт в поле другой (атака E5,
//! `dacc_knowledge::attacks`).

use std::{fmt, hash, marker::PhantomData};

/// Оси, на которые опирается сама схема методологии.
///
/// Уровень соответствия, владение и радиус объявляются на подсистему,
/// команда — ось владения. Оси продукта сверх этих двух не поддерживаются:
/// схема на них не ссылается, а объявлять их впрок — лишнее обязательство.
pub mod axis {
    /// Подсистема: единица владения, уровня соответствия и радиуса.
    #[derive(Debug)]
    pub enum Subsystem {}
    /// Команда, которой принадлежит подсистема.
    #[derive(Debug)]
    pub enum Team {}
}

/// Значение оси таксономии `A`.
pub struct Taxon<A> {
    name: &'static str,
    axis: PhantomData<fn() -> A>,
}

impl<A> Taxon<A> {
    /// Только для `declare_taxonomy!`. В тексте реестра вызов отвергается сканом.
    #[doc(hidden)]
    #[must_use]
    pub const fn __new_unchecked(name: &'static str) -> Self {
        Self {
            name,
            axis: PhantomData,
        }
    }

    /// Имя значения — идентификатор, как его объявил продукт.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        self.name
    }
}

// Реализации без ограничений на `A`: ось — маркер без значений, и границы
// `A: Clone` и т. п., которые вывел бы `derive`, были бы бессмысленны.
impl<A> Clone for Taxon<A> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A> Copy for Taxon<A> {}

impl<A> PartialEq for Taxon<A> {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl<A> Eq for Taxon<A> {}

impl<A> hash::Hash for Taxon<A> {
    fn hash<H: hash::Hasher>(&self, state: &mut H) {
        self.name.hash(state);
    }
}

impl<A> fmt::Debug for Taxon<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Taxon").field(&self.name).finish()
    }
}

/// Объявление значений осей таксономии продукта.
///
/// Порождает модуль констант на каждую ось, поэтому `taxon!(Subsystem, Foo)`
/// при опечатке даёт `unresolved path`, а не проходит молча. Имя оси обязано
/// быть одним из [`axis`], иначе ошибка компиляции.
///
/// Каждый порождённый элемент документирован: таксономия собирается под
/// строгим профилем lints продукта (решение 16).
#[macro_export]
macro_rules! declare_taxonomy {
    ($($axis:ident => [$($value:ident),* $(,)?]),* $(,)?) => {
        $(
            #[doc = concat!("Значения оси `", stringify!($axis), "`.")]
            #[allow(
                non_upper_case_globals,
                non_snake_case,
                reason = "имена значений задаёт вызывающий; у развёртки в чужом крейте expect мог бы не сработать"
            )]
            pub mod $axis {
                /// Ось значений этого модуля.
                pub type Axis = $crate::axis::$axis;
                $(
                    #[doc = concat!("Значение `", stringify!($value), "`.")]
                    pub const $value: $crate::Taxon<Axis> = $crate::Taxon::__new_unchecked(stringify!($value));
                )*
                /// Все значения оси в порядке объявления.
                pub const ALL: &[$crate::Taxon<Axis>] = &[$($value),*];
            }
        )*
    };
}

/// Значение таксономии. Резолвится как путь: `taxon!(Subsystem, Storage)`.
#[macro_export]
macro_rules! taxon {
    ($axis:ident, $value:ident) => {
        $axis::$value
    };
}

#[cfg(test)]
#[expect(
    clippy::allow_attributes,
    reason = "allow внутри макроса нужен чужим крейтам; здесь он развёрнут в собственном"
)]
/// Проверка макроса `declare_taxonomy!`. Модуль открыт, чтобы порождённые
/// макросом `pub`-модули были достижимы, как в крейте продукта.
pub mod tests {
    crate::declare_taxonomy! {
        Subsystem => [Executor, Storage],
        Team => [CoreDb],
    }

    #[test]
    fn taxon_resolves_by_path() {
        assert_eq!(taxon!(Subsystem, Storage).as_str(), "Storage");
        assert_eq!(Subsystem::ALL.len(), 2);
        assert_eq!(Team::ALL, &[Team::CoreDb]);
    }
}

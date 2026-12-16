//! Виды независимости проверки и сравнение сторон (ADR-2026-066, работа
//! w-land-independence): какой вид независимости требует радиус работы и
//! удовлетворяет ли ему проверяющий относительно автора и приземляющего.
//!
//! Честность. Идентичности в профилях объявлены, не аттестованы
//! (`DACC_EXECUTOR`, запись `admission!`): сравнение проверяет, что объявления
//! различны, а не что за ними разные существа. Признаки, которых нет в
//! профиле, — команда, таксон, сторона контракта — сравнить нечем; их
//! заменяет ближайший вид, который ADR-66 называет и профиль выражает.
//!
//! Виды упорядочены по силе, и каждый включает «не автор» (другой профиль):
//!
//! - [`Kind::NotAuthor`] — другой профиль. Приземление его не требует: ниже
//!   этого порога записи `review!` нет, как в ADR-66 («выше „не автор“»);
//! - [`Kind::DifferentIdentity`] — другая идентичность: другой человек, у
//!   агентов другая пара (имя, модель); два профиля одного человека или одного
//!   агента — одна идентичность;
//! - [`Kind::DifferentModel`] — у агентов другая модель; человек отличается от
//!   любого агента;
//! - [`Kind::DifferentVendor`] — у агентов другой поставщик, первый сегмент
//!   имени модели (`claude-opus-5-5` — `claude`); признак эвристический;
//! - [`Kind::TwoHumans`] — две подписи человека: проверяющий и приземляющий
//!   — два разных человека. Автором может быть агент.

use crate::record::{field_text, flat, slug_of};

/// Вид независимости проверки.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    NotAuthor,
    DifferentIdentity,
    DifferentModel,
    DifferentVendor,
    TwoHumans,
}

impl Kind {
    /// Имя вида в тексте отказа.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::NotAuthor => "not-author",
            Kind::DifferentIdentity => "different-identity",
            Kind::DifferentModel => "different-model",
            Kind::DifferentVendor => "different-vendor",
            Kind::TwoHumans => "two-humans",
        }
    }

    /// Приземление требует записи `review!` для всего выше «не автор».
    pub(crate) fn needs_review(self) -> bool {
        self != Kind::NotAuthor
    }
}

/// Радиус и требуемый им вид независимости — единственная таблица, по
/// возрастанию радиуса. Правая колонка — что `BlastRadius::required_independence`
/// называет для радиуса и чем его заменяет профиль (см. документацию модуля).
pub(crate) const RADIUS_KINDS: &[(&str, Kind, &str)] = &[
    ("local", Kind::NotAuthor, "NotAuthor"),
    ("crate", Kind::DifferentIdentity, "OutsideTeam"),
    ("contract", Kind::DifferentModel, "BothContractSides"),
    ("persistent", Kind::DifferentVendor, "OutsideTaxon"),
    ("irreversible", Kind::TwoHumans, "TwoHumanSignatures"),
];

/// Вид, которого требует радиус; радиус вне таблицы — `None`.
pub(crate) fn kind_for(radius: &str) -> Option<Kind> {
    RADIUS_KINDS
        .iter()
        .find(|(name, _, _)| *name == radius)
        .map(|(_, kind, _)| *kind)
}

/// Место радиуса в таблице: больше — строже.
pub(crate) fn rank(radius: &str) -> Option<usize> {
    RADIUS_KINDS.iter().position(|(name, _, _)| *name == radius)
}

/// Объявленная идентичность профиля.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Identity {
    Human { name: String },
    Agent { name: String, model: String },
}

impl Identity {
    /// Идентичность из записи `admission!`: поле `identity`; нечитаемое — `None`.
    pub(crate) fn of_record(text: &str) -> Option<Identity> {
        let value = field_text(text, "identity")?;
        let names = literals(&value);
        if value.contains("Identity::Agent") {
            Some(Identity::Agent {
                name: names.first()?.clone(),
                model: names.get(1)?.clone(),
            })
        } else if value.contains("Identity::Human") {
            Some(Identity::Human {
                name: names.first()?.clone(),
            })
        } else {
            None
        }
    }

    fn describe(&self) -> String {
        match self {
            Identity::Human { name } => format!("human {name}"),
            Identity::Agent { name, model } => format!("agent {name}, model {model}"),
        }
    }
}

/// Строковые литералы значения по порядку.
fn literals(value: &str) -> Vec<String> {
    value
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Сторона сравнения: профиль и его идентичность.
#[derive(Clone, Debug)]
pub(crate) struct Party {
    pub(crate) profile: String,
    pub(crate) identity: Identity,
}

impl Party {
    pub(crate) fn describe(&self) -> String {
        format!("{} ({})", self.profile, self.identity.describe())
    }
}

/// Какая сторона сравнивается с проверяющим.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    Author,
    Landing,
}

impl Role {
    fn label(self) -> &'static str {
        match self {
            Role::Author => "author",
            Role::Landing => "landing executor",
        }
    }
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Поставщик по имени модели: первый сегмент до `-`, `/`, `:` или пробела.
pub(crate) fn vendor(model: &str) -> String {
    let model = model.trim().to_lowercase();
    model
        .split(['-', '/', ':', ' '])
        .next()
        .unwrap_or("")
        .to_owned()
}

fn same_identity(a: &Identity, b: &Identity) -> bool {
    match (a, b) {
        (Identity::Human { name: x }, Identity::Human { name: y }) => same(x, y),
        (
            Identity::Agent {
                name: n1,
                model: m1,
            },
            Identity::Agent {
                name: n2,
                model: m2,
            },
        ) => same(n1, n2) && same(m1, m2),
        _ => false,
    }
}

/// Проверяющий удовлетворяет `kind` относительно стороны `other` в роли
/// `role`; отказ называет сравнение (`reviewer vs <роль> (<вид>)`) и причину.
///
/// Две подписи человека сравнивают проверяющего с приземляющим; относительно
/// автора вид слабее — другая идентичность, потому что автором может быть
/// агент.
pub(crate) fn satisfies(
    kind: Kind,
    role: Role,
    reviewer: &Party,
    other: &Party,
) -> Result<(), String> {
    let label = role.label();
    let fail = |why: String| -> Result<(), String> {
        Err(format!("reviewer vs {label} ({}): {why}", kind.name()))
    };
    let (r, o) = (reviewer.describe(), other.describe());
    if reviewer.profile == other.profile {
        return fail(format!("the reviewer {r} is the {label} profile itself"));
    }
    if kind == Kind::NotAuthor {
        return Ok(());
    }
    if kind == Kind::TwoHumans && role == Role::Landing {
        let (Identity::Human { name: x }, Identity::Human { name: y }) =
            (&reviewer.identity, &other.identity)
        else {
            let which = if matches!(reviewer.identity, Identity::Human { .. }) {
                format!("the {label} {o}")
            } else {
                format!("the reviewer {r}")
            };
            return fail(format!(
                "two human signatures are required and {which} is not a human"
            ));
        };
        return if same(x, y) {
            fail(format!(
                "the reviewer {r} and the {label} {o} are one human, one signature"
            ))
        } else {
            Ok(())
        };
    }
    if same_identity(&reviewer.identity, &other.identity) {
        return fail(format!(
            "the reviewer {r} has the same identity as the {label} {o}"
        ));
    }
    if let (Identity::Agent { model: x, .. }, Identity::Agent { model: y, .. }) =
        (&reviewer.identity, &other.identity)
    {
        if kind == Kind::DifferentModel && same(x, y) {
            return fail(format!(
                "the reviewer {r} runs the same model {x} as the {label} {o}"
            ));
        }
        if kind == Kind::DifferentVendor && vendor(x) == vendor(y) {
            return fail(format!(
                "the reviewer {r} has the same vendor {} (from the model name) as the {label} {o}",
                vendor(x)
            ));
        }
    }
    Ok(())
}

/// Проверяющий записи `review!`: профиль, посторонний или нечитаемое.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Reviewer {
    Profile(String),
    Outside,
    Unreadable,
}

impl Reviewer {
    /// Из поля `reviewer` записи: `Reviewer::Profile(crate::admission::a_x)` —
    /// профиль `a-x`; `Reviewer::Outside { … }` не профиль и не считается.
    pub(crate) fn of_record(text: &str) -> Reviewer {
        let Some(value) = field_text(text, "reviewer") else {
            return Reviewer::Unreadable;
        };
        let value = flat(&value);
        if let Some(inner) = value.strip_prefix("Reviewer::Profile(") {
            let inner = inner.split(')').next().unwrap_or("");
            return slug_of(inner).map_or(Reviewer::Unreadable, Reviewer::Profile);
        }
        if value.starts_with("Reviewer::Outside") {
            Reviewer::Outside
        } else {
            Reviewer::Unreadable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agent(profile: &str, name: &str, model: &str) -> Party {
        Party {
            profile: profile.into(),
            identity: Identity::Agent {
                name: name.into(),
                model: model.into(),
            },
        }
    }

    fn human(profile: &str, name: &str) -> Party {
        Party {
            profile: profile.into(),
            identity: Identity::Human { name: name.into() },
        }
    }

    #[test]
    fn the_table_rises_with_the_radius_and_local_needs_no_review() {
        let radii: Vec<&str> = RADIUS_KINDS.iter().map(|(r, _, _)| *r).collect();
        assert_eq!(
            radii,
            ["local", "crate", "contract", "persistent", "irreversible"]
        );
        assert!(!kind_for("local").expect("local").needs_review());
        for radius in &radii[1..] {
            assert!(kind_for(radius).expect("в таблице").needs_review());
        }
        assert_eq!(kind_for("galaxy"), None);
        assert!(rank("crate") < rank("irreversible"));
    }

    #[test]
    fn every_kind_refuses_the_same_profile() {
        let a = agent("a-x", "N", "m-1");
        for (_, kind, _) in RADIUS_KINDS {
            let err = satisfies(*kind, Role::Author, &a, &a).expect_err("тот же профиль");
            assert!(
                err.contains("reviewer vs author") && err.contains("a-x"),
                "{err}"
            );
        }
    }

    #[test]
    fn identity_is_a_name_for_humans_and_a_pair_for_agents() {
        let by = |a: &Party, b: &Party| satisfies(Kind::DifferentIdentity, Role::Author, a, b);
        assert!(by(&human("a-1", "Анна"), &human("a-2", " анна ")).is_err());
        by(&human("a-1", "Анна"), &human("a-2", "Борис")).expect("разные люди независимы");
        assert!(by(&agent("a-1", "C", "m"), &agent("a-2", "C", "m")).is_err());
        by(&agent("a-1", "C", "m"), &agent("a-2", "C", "n"))
            .expect("агенты разных моделей независимы");
        by(&agent("a-1", "C", "m"), &human("a-2", "C")).expect("агент и человек независимы");
    }

    #[test]
    fn model_and_vendor_are_compared_between_agents_only() {
        let model = |a: &Party, b: &Party| satisfies(Kind::DifferentModel, Role::Author, a, b);
        assert!(model(
            &agent("a-1", "A", "claude-opus"),
            &agent("a-2", "B", "claude-opus")
        )
        .is_err());
        model(
            &agent("a-1", "A", "claude-opus"),
            &agent("a-2", "B", "claude-sonnet"),
        )
        .expect("разные модели независимы");
        model(&human("a-1", "Анна"), &agent("a-2", "B", "claude-opus"))
            .expect("человек и агент независимы по модели");
        let vendor_of = |a: &Party, b: &Party| satisfies(Kind::DifferentVendor, Role::Author, a, b);
        assert!(vendor_of(
            &agent("a-1", "A", "Claude-opus"),
            &agent("a-2", "B", "claude-sonnet")
        )
        .is_err());
        vendor_of(
            &agent("a-1", "A", "claude-opus"),
            &agent("a-2", "B", "mimo-v2"),
        )
        .expect("разные вендоры независимы");
        assert_eq!(vendor("gpt/4o"), "gpt");
    }

    #[test]
    fn two_humans_compare_the_reviewer_with_the_landing_executor() {
        let landing = |r: &Party, l: &Party| satisfies(Kind::TwoHumans, Role::Landing, r, l);
        landing(&human("a-1", "Анна"), &human("a-2", "Борис"))
            .expect("двое разных людей независимы при посадке");
        assert!(landing(&human("a-1", "Анна"), &human("a-2", "Анна")).is_err());
        assert!(landing(&agent("a-1", "A", "m"), &human("a-2", "Борис")).is_err());
        assert!(landing(&human("a-1", "Анна"), &agent("a-2", "A", "m")).is_err());
        // Относительно автора вид слабее: автором может быть агент.
        let author = |r: &Party, a: &Party| satisfies(Kind::TwoHumans, Role::Author, r, a);
        author(&human("a-1", "Анна"), &agent("a-2", "A", "m"))
            .expect("человек ревьюит автора-агента");
        assert!(author(&human("a-1", "Анна"), &human("a-2", "Анна")).is_err());
    }

    #[test]
    fn identity_and_reviewer_are_read_from_record_text() {
        let admission = "dacc_work::admission!(\"a-x\",\n    identity: Identity::Agent { name: NonEmptyStr::new(\"Claude\"), model: NonEmptyStr::new(\"claude-opus-5-5\") },\n    rights: Rights { authorship: true },\n);";
        assert_eq!(
            Identity::of_record(admission),
            Some(Identity::Agent {
                name: "Claude".into(),
                model: "claude-opus-5-5".into()
            })
        );
        assert_eq!(Identity::of_record("x!(\"a\", rights: 1,);"), None);
        let review = |reviewer: &str| {
            format!("review!(\"v\",\n    // reviewer: Reviewer::Profile(crate::admission::a_fake)\n    reviewer: {reviewer},\n);")
        };
        assert_eq!(
            Reviewer::of_record(&review("Reviewer::Profile(crate::admission::a_maintainer)")),
            Reviewer::Profile("a-maintainer".into())
        );
        assert_eq!(
            Reviewer::of_record(&review(
                "Reviewer::Outside { name: NonEmptyStr::new(\"X\") }"
            )),
            Reviewer::Outside
        );
        assert_eq!(
            Reviewer::of_record(&review("Strange")),
            Reviewer::Unreadable
        );
    }
}

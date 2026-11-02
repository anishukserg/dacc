use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-pattern-string-literal",
    title: NonEmptyStr::new("Строковые литералы в шаблоне"),
    slice: crate::slice::s_rules_language,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_070),
    taxon: taxon!(Subsystem, Scan),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Атом в кавычках сопоставляется со значением строкового литерала (обычного и сырого) точно, по началу и без учёта регистра ASCII; литерал вне атома не сопоставляется; храповик: префикс вместо точного значения и форма без учёта регистра вместо учитывающей ловят не меньше и ручки не требуют, обратные замены — ручка pattern changed; тест на трёх гейтах AngaraBase (direct_env_guard, dialect_governance, pg_leak_deny), у pg_leak_deny — только литерал, начинающийся с pg_catalog."),
);

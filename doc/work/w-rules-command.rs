use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-rules-command",
    title: NonEmptyStr::new("Команда rules: проверка правил с кодом выхода"),
    slice: crate::slice::s_pilot_angarabase,
    origin: WorkOrigin::Request(crate::intake::i_pilot_rules_run),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("cargo dacc rules [--format json] судит правила всех членов, как шаг rules калитки, без сборки и без прочих шагов, печатает полный перечень нарушений без обрезки и отказывает с кодом выхода при нарушении; проект зовёт её из своего CI вместо скрипта поверх status."),
);

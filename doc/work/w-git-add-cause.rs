use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-git-add-cause",
    title: NonEmptyStr::new("Отказ git-add-failed молчит о причине от git"),
    slice: crate::slice::s_1_2_0_day_fixes,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Подсказка отказа git-add-failed обещает причину от git в выводе выше (crates/dacc-cli/src/hint.rs:60), а work done строит дерево будущего коммита с stderr git в /dev/null (crates/dacc-cli/src/work_done/candidate.rs:23): путь, которого нет, даёт отказ без причины") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Отказ git-add-failed у work done, и у commit, если там так же, несёт причину от git: строку stderr git add (например pathspec … did not match any files) печатает отказ или строка перед ним. Тест, красный до правки: work done <w> -- <путь, которого нет> — вывод называет путь и причину git."),
);

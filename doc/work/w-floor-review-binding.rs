use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-floor-review-binding",
    title: NonEmptyStr::new("Подъём пола атак не обесценивает проверку"),
    slice: crate::slice::s_gate_robustness,
    origin: WorkOrigin::Request(crate::intake::i_floor_review_gap),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Различие дерева приземления и проверенного коммита, сводящееся к подъёму doctest_floor в dacc.toml (ужесточение), привязкой проверки не считается расхождением; любое иное изменение dacc.toml — расхождение; тест на работу с новыми атаками, приземляемую по привязанной проверке."),
);

use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-alias-shadow",
    title: NonEmptyStr::new("Вызов инструмента в дереве не зависит от перекрытия подкоманды алиасом"),
    slice: crate::slice::s_gate_speed,
    origin: WorkOrigin::Toil {
        justification: NonEmptyStr::new("cargo на каждый вызов cargo dacc в дереве пишет, что алиас, перекрывающий установленный cargo-dacc, станет ошибкой (cargo#10049): 254 байта шума на вызов и будущая поломка всех вызовов в дереве; глобальный бинарь при этом служит другим проектам и убираться не может"),
    },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("В дереве DACC вызов cargo dacc не печатает предупреждение о перекрытии внешней подкоманды и не зависит от поведения, которое cargo обещает сделать ошибкой, при установленном глобальном cargo-dacc; инструмент в дереве по-прежнему запускается из исходников дерева, а глобальный бинарь других проектов не затронут; тест держит это условие."),
);

use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-heavy-queue",
    title: NonEmptyStr::new("Очередь тяжёлых шагов калитки по flock на пути из настройки"),
    slice: crate::slice::s_1_2_0_test_speed,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_084),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Тяжёлые шаги калитки (тесты, ночные шаги) берут flock LOCK_EX через std::fs::File::try_lock на пути из переменной окружения, по умолчанию свой путь dacc в XDG_RUNTIME_DIR. Ожидание со строкой «жду очередь» и тайм-аутом. Тест: два прогона идут по очереди."),
);

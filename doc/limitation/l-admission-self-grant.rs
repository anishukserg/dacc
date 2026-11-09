use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-admission-self-grant",
    title: NonEmptyStr::new("Профиль расширяет себе права обычным коммитом"),
    violated: NonEmptyStr::new(
        "Право ослаблять храповик выдаёт владелец: расширение прав записи admission! — ручка ослабления, и коммит с ним требует трейлера Dacc-Loosen и приземляется только профилем с правом loosen (решение 61)."
    );
    status: LimitationStatus::Resolved(crate::work::w_admission_loosen)
);

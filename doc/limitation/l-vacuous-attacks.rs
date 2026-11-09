use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-vacuous-attacks",
    title: NonEmptyStr::new("Атаки без названной причины отказа"),
    violated: NonEmptyStr::new(
        "Каждая атака отказывает по названной причине: compile_fail несёт код ошибки или проверку сообщения, атака проверяет механизм DACC, а не стандартной библиотеки, и пол прошедших атак равен их числу."
    );
    status: LimitationStatus::Resolved(crate::work::w_attack_precision)
);

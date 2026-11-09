use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-machine-refusals",
    title: NonEmptyStr::new("Отказ инструмента рвал машинный контракт"),
    violated: NonEmptyStr::new(
        "Отказ отвечает машиночитаемо в каждом режиме: --format json получает dacc-error с полем legitimate, xml-формат либо поддержан, либо отвергнут кодом причины, и контракт help объявляет каждый поддерживаемый формат."
    );
    status: LimitationStatus::Resolved(crate::work::w_machine_refusals)
);

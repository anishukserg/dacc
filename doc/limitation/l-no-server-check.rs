use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-no-server-check",
    title: NonEmptyStr::new("Локальный обход хуков не ловится серверной проверкой"),
    violated: NonEmptyStr::new(
        "Проверка срабатывает на компиляции, коммите, закрытии работы и до push, но не на сервере: коммит с --no-verify и push без хука не ловит ничто, а серверной проверки у проекта нет"
    );
    status: LimitationStatus::Accepted(NonEmptyStr::new(
        "Решение 83: CI на GitHub не будет, push ничем не тормозится. Остаточный риск принят; проект, которому нужна серверная проверка, запускает в своём необязательном раннере те же команды (cargo dacc gate --full, cargo dacc push-check) без своего списка шагов."
    ))
);

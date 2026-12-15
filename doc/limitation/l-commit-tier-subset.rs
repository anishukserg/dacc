use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-commit-tier-subset",
    title: NonEmptyStr::new("Коммит с ключом профиля не гоняет тяжёлые тесты"),
    violated: NonEmptyStr::new(
        "Когда в dacc.toml задан ключ профиля тестов коммита, калитка коммита гоняет только тесты профиля: правка может сломать тяжёлый тест (e2e) и пройти коммит; ловит приземление работы, где идут все тесты"
    );
    status: LimitationStatus::Accepted(NonEmptyStr::new(
        "Решение 84: коммит быстрее в разы ценой того, что тяжёлые тесты идут на посадке и в gate --full. Вердикт коммита называет число тестов вне профиля; без ключа гоняются все тесты, как в 1.1."
    ))
);

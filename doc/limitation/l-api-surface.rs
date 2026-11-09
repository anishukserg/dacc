use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-api-surface",
    title: NonEmptyStr::new("Публичная поверхность крейтов неполна"),
    violated: NonEmptyStr::new(
        "Фасад реэкспортирует всю схему методологии; ошибки скана реализуют std::error::Error и расширяемы; в публичной поверхности нет типов-ссылок, которые скан никогда не порождает."
    );
    status: LimitationStatus::Resolved(crate::work::w_api_surface)
);

//! Текст отказа, собранный при вычислении константы (работа w-1-1-0-limitation-ratchet).
//!
//! `panic!` в константе принимает литерал или единственный `{}` со строкой, а сообщение храповика
//! обязано назвать работу, которую знает только вычисление: имя работы вклеивается между кусками
//! литералов в буфер. Имена здесь служат порождённому коду, а не проектам: перечень открытого
//! API они не пополняют.

/// Сколько байт текста держит буфер; лишнее обрезается, а начало с именем записи остаётся.
const CAPACITY: usize = 512;

/// Текст отказа в буфере постоянного размера.
#[doc(hidden)]
#[derive(Debug)]
pub struct Refusal {
    bytes: [u8; CAPACITY],
    len: usize,
}

/// Склеивает куски в текст отказа. Функция `const`: зовёт её порождённый скан код внутри константы.
#[doc(hidden)]
#[must_use]
pub const fn __refusal(parts: &[&str]) -> Refusal {
    let mut bytes = [0u8; CAPACITY];
    let mut len = 0;
    let mut i = 0;
    while i < parts.len() {
        let part = parts[i].as_bytes();
        let mut j = 0;
        while j < part.len() && len < CAPACITY {
            bytes[len] = part[j];
            len += 1;
            j += 1;
        }
        i += 1;
    }
    Refusal { bytes, len }
}

impl Refusal {
    /// Текст отказа; обрезка посреди символа — ошибка вычисления, а не молчаливый обрывок.
    #[doc(hidden)]
    #[must_use]
    pub const fn as_str(&self) -> &str {
        match core::str::from_utf8(self.bytes.split_at(self.len).0) {
            Ok(text) => text,
            Err(_) => panic!("dacc: a refusal text was cut inside a character"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Куски склеиваются по порядку, пустой набор даёт пустой текст.
    #[test]
    fn parts_join_in_order() {
        const TEXT: Refusal = __refusal(&["a ", "w-x", " b"]);
        assert_eq!(TEXT.as_str(), "a w-x b");
        assert_eq!(__refusal(&[]).as_str(), "");
    }

    /// Лишнее обрезается по размеру буфера, а начало остаётся.
    #[test]
    fn an_overlong_text_is_cut_at_the_capacity() {
        let long = "x".repeat(CAPACITY + 40);
        let text = __refusal(&["dacc: ", &long]);
        assert_eq!(text.as_str().len(), CAPACITY);
        assert!(text.as_str().starts_with("dacc: xxx"));
    }
}

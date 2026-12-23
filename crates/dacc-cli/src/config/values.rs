//! Разбор значений ключей `dacc.toml`: путь, набор типов, команда, шаблон темы.

/// Путь каталога от корня репозитория, без хвостовых `/`.
pub(super) fn directory(key: &str, value: &str, example: &str) -> Result<String, String> {
    let path = value.trim_end_matches('/');
    if path.is_empty() {
        return Err(format!("key `{key}` has an empty value"));
    }
    // Каталог лежит внутри репозитория: абсолютный путь, диск Windows и `..`
    // выводили бы инструмент за его пределы.
    let drive = path.as_bytes().get(1) == Some(&b':');
    let outside =
        value.starts_with(['/', '\\']) || drive || path.split(['/', '\\']).any(|part| part == "..");
    if outside {
        return Err(format!(
            "key `{key}` takes a path inside the repository, not `{value}`; a valid entry is `{example}`"
        ));
    }
    Ok(path.to_owned())
}

/// Пути через пробел, каждый — как путь каталога или файла внутри репозитория.
pub(super) fn paths(key: &str, value: &str, example: &str) -> Result<Vec<String>, String> {
    let words: Vec<&str> = value.split_whitespace().collect();
    if words.is_empty() {
        return Err(format!("key `{key}` has an empty value"));
    }
    words
        .into_iter()
        .map(|word| directory(key, word, example))
        .collect()
}

/// Пути защищаемых файлов (`quality_files`, `quality_baselines`): как `paths`, но ещё без компонента
/// `.` и пустого компонента (`./a`, `a//b`) — такой элемент совпал бы с путём из изменения лишь по
/// виду и молча ничего не защитил бы. Хвостовой `/` — признак каталога от корня и остаётся в элементе
/// ровно одним: `ci/` не то же, что `ci` (имя файла в любом каталоге).
pub(super) fn protected_paths(
    key: &str,
    value: &str,
    example: &str,
) -> Result<Vec<String>, String> {
    let mut list = paths(key, value, example)?;
    for (word, path) in value.split_whitespace().zip(&mut list) {
        if path
            .split(['/', '\\'])
            .any(|part| part.is_empty() || part == ".")
        {
            return Err(format!(
                "key `{key}` takes a path from the repository root without `.` or empty parts, not `{word}`; a valid entry is `{example}`"
            ));
        }
        if word.ends_with('/') {
            path.push('/');
        }
    }
    Ok(list)
}

/// Набор типов темы через пробел; тип пишется прописными латинскими буквами —
/// иначе тема с ним не совпала бы ни с одним типом набора.
pub(super) fn types(key: &str, value: &str) -> Result<Vec<String>, String> {
    let types: Vec<String> = value.split_whitespace().map(str::to_owned).collect();
    if types.is_empty() {
        return Err(format!("key `{key}` names no subject type"));
    }
    if let Some(kind) = types
        .iter()
        .find(|kind| !kind.bytes().all(|b| b.is_ascii_uppercase()))
    {
        return Err(format!(
            "key `{key}`: type `{kind}` is not in uppercase Latin letters"
        ));
    }
    Ok(types)
}

/// Команда проекта: разбивается по пробелам, первое слово — программа,
/// остальные — её аргументы.
///
/// Оболочка не запускается: `&&`, `|`, перенаправления и кавычки в значении не
/// работают — они стали бы обычными аргументами программы. Составную проверку
/// проект прячет в свой скрипт и называет здесь его.
pub(super) fn command(key: &str, value: &str) -> Result<Vec<String>, String> {
    let words: Vec<String> = value.split_whitespace().map(str::to_owned).collect();
    if words.is_empty() {
        return Err(format!("key `{key}` has an empty value"));
    }
    Ok(words)
}

/// Шаблон темы: подстановки только `{scope}` и `{id}`. Неизвестная осталась бы
/// в теме буквально, и служебный коммит ушёл бы в историю с `{work}` в теме.
pub(super) fn template(key: &str, value: &str) -> Result<String, String> {
    let mut rest = value;
    while let Some(at) = rest.find('{') {
        let (name, tail) = rest[at + 1..]
            .split_once('}')
            .ok_or_else(|| format!("key `{key}`: `{{` without `}}`"))?;
        if name != "scope" && name != "id" {
            return Err(format!(
                "key `{key}`: unknown substitution `{{{name}}}` — only `{{scope}}` and `{{id}}`"
            ));
        }
        rest = tail;
    }
    Ok(value.to_owned())
}

/// Ссылка на коммит: шестнадцатеричная сокращённая или полная запись хэша.
/// Существование коммита проверяет проверка прав, а не разбор настройки.
pub(super) fn commit_ref(key: &str, value: &str) -> Result<String, String> {
    let hex = (4..=64).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_hexdigit());
    if !hex {
        return Err(format!(
            "key `{key}` takes a commit hash in hexadecimal, not `{value}`; a valid entry is `f5b4196`"
        ));
    }
    Ok(value.to_owned())
}

/// Неотрицательное целое значение ключа; отказ называет, что число значит (`what`), и годную запись.
fn plain_number(key: &str, value: &str, what: &str, valid: &str) -> Result<usize, String> {
    value.parse().map_err(|_| {
        format!("key `{key}` takes a number of {what}, not `{value}`; a valid entry is `{valid}`")
    })
}

/// Ёмкость долга: число записей известного долга. Нуль допустим — долга нет совсем.
pub(super) fn debt_capacity(key: &str, value: &str) -> Result<usize, String> {
    plain_number(key, value, "known debt entries", "20")
}

/// Пол числа прошедших тестов (работа w-gate-tests-floor). Нуль допустим и ничего не требует.
pub(super) fn tests_floor(key: &str, value: &str) -> Result<usize, String> {
    plain_number(key, value, "passed tests", "1200")
}

/// Виды цели cargo — таблицы манифеста `[lib]`, `[[bin]]`, `[[test]]`, `[[bench]]`, `[[example]]`, как
/// в отказе шага тестов; вид стоит в середине ключа `член/вид/цель`.
pub(crate) const TARGET_KINDS: [&str; 5] = ["lib", "bin", "test", "bench", "example"];

/// Имена целей через пробел (работа w-nextest-harness-silent): `цель`, `член/цель` или
/// `член/вид/цель`, вид — один из [`TARGET_KINDS`]; имя — латинские буквы, цифры, `_`, `-` и `.`,
/// как у цели cargo. Другая запись не совпала бы ни с одной целью, и ключ молча ничего не разрешил бы.
pub(super) fn target_names(key: &str, value: &str) -> Result<Vec<String>, String> {
    let name = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
    };
    let words: Vec<&str> = value.split_whitespace().collect();
    if words.is_empty() {
        return Err(format!("key `{key}` has an empty value"));
    }
    let valid = |word: &str| {
        let parts: Vec<&str> = word.split('/').collect();
        match parts.as_slice() {
            [target] => name(target),
            [member, target] => name(member) && name(target),
            [member, kind, target] => name(member) && TARGET_KINDS.contains(kind) && name(target),
            _ => false,
        }
    };
    if let Some(word) = words.iter().find(|word| !valid(word)) {
        return Err(format!(
            "key `{key}` takes target names, `target`, `member/target` or `member/kind/target` (kind is one of lib, bin, test, bench, example), separated by spaces, not `{word}`; a valid entry is `engine-wal`"
        ));
    }
    Ok(words.into_iter().map(str::to_owned).collect())
}

/// Окно хранения чистки каталогов сборки (работа w-build-dir-sweep): число дней, не меньше одного.
/// Нуль отказ: окно в нуль дней удалило бы всё, что сборка этой минуты не назвала.
pub(super) fn sweep_keep_days(key: &str, value: &str) -> Result<u64, String> {
    match value.parse::<u64>() {
        Ok(days) if days >= 1 => Ok(days),
        _ => Err(format!(
            "key `{key}` takes a number of days above zero, not `{value}`; a valid entry is `3`"
        )),
    }
}

/// Имя профиля nextest: латинские буквы, цифры, `_` и `-`, первым не `-`. Имя уходит в командную
/// строку `cargo nextest run --profile <имя>`, и всё прочее — пробел, `/`, `.` — не
/// профиль, а ошибка, которую nextest назвал бы позже и хуже.
pub(super) fn profile_name(key: &str, value: &str) -> Result<String, String> {
    let valid = !value.starts_with('-')
        && !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if !valid {
        return Err(format!(
            "key `{key}` takes a nextest profile name of letters, digits, `_` and `-`, not `{value}`; a valid entry is `fast`"
        ));
    }
    Ok(value.to_owned())
}

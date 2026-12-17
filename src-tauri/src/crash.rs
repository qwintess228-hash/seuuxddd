use std::path::Path;
use crate::paths;

pub fn analyze(profile_id: &str) -> Vec<String> {
    let game = paths::profile_game_dir(profile_id);
    let mut text = String::new();
    if let Ok(log) = std::fs::read_to_string(game.join("logs").join("latest.log")) { text.push_str(&log); }
    if let Ok(entries) = std::fs::read_dir(game.join("crash-reports")) {
        for entry in entries.flatten() {
            if let Ok(s) = std::fs::read_to_string(entry.path()) { text.push_str(&s); text.push('\n'); }
        }
    }
    if text.is_empty() { return vec!["Логи не найдены. Запустите игру хотя бы один раз.".into()]; }
    let mut out = Vec::new();
    let rules: &[(&str, &str)] = &[
        ("java.lang.OutOfMemoryError", "Не хватает оперативной памяти. Увеличьте ОЗУ в настройках сборки."),
        ("UnsupportedClassVersionError", "Неверная версия Java. Установите Java 17 или 21 для этой версии игры."),
        ("NoSuchMethodError", "Конфликт версий модов или библиотек. Проверьте совместимость модов."),
        ("ClassNotFoundException", "Отсутствует обязательная библиотека или мод. Установите зависимости."),
        ("ModResolutionException", "Конфликт зависимостей модов. Отключите несовместимые моды."),
        ("GLFW error", "Ошибка драйвера OpenGL. Обновите драйвер видеокарты."),
        ("Pixel format not accelerated", "Видеокарта или драйвер не поддерживают нужный OpenGL."),
        ("DuplicateModsFoundException", "Найдены дубликаты модов. Удалите повторяющиеся .jar файлы."),
    ];
    for (needle, advice) in rules {
        if text.contains(needle) { out.push(format!("{} — {}", needle, advice)); }
    }
    let re = regex::Regex::new(r"(?i)([\w\-. ]+\.jar)").unwrap();
    if let Some(cap) = re.captures(&text) {
        out.push(format!("Вероятный виновник: {}", &cap[1]));
    }
    if out.is_empty() { out.push("Явная причина не найдена. Проверьте консоль и crash-report.".into()); }
    out
}

pub fn tail_log(profile_id: &str, max_lines: usize) -> Vec<String> {
    let path = paths::profile_game_dir(profile_id).join("logs").join("latest.log");
    let Ok(content) = std::fs::read_to_string(path) else { return Vec::new(); };
    content.lines().rev().take(max_lines).collect::<Vec<_>>().into_iter().rev().map(String::from).collect()
}

pub fn exists(profile_id: &str) -> bool {
    Path::new(&paths::profile_game_dir(profile_id).join("logs").join("latest.log")).exists()
}
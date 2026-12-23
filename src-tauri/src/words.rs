//! The menu's words, in the user's language: Chinese when macOS is, otherwise English. The page has its own (ui/words.js).
use objc2_foundation::NSLocale;

pub fn chinese() -> bool {
    NSLocale::preferredLanguages().iter().next().is_some_and(|l| l.to_string().starts_with("zh"))
}

pub struct Words {
    pub on: &'static str,
    pub off: &'static str,
    pub taken: &'static str,
    pub sources: &'static str,
    pub nobody: &'static str,
    pub sound: &'static str,
    pub login: &'static str,
    pub quit: &'static str,
}

const ZH: Words = Words {
    on: "已連上 hc",
    off: "hc 沒有在執行",
    taken: "瀏海上是「{}」的島，先讓開",
    sources: "顯示哪些來源",
    nobody: "還沒有來源",
    sound: "音效",
    login: "登入時打開",
    quit: "結束 flockbell",
};

const EN: Words = Words {
    on: "Connected to hc",
    off: "hc is not running",
    taken: "“{}” has its island on the notch",
    sources: "Show",
    nobody: "No sources yet",
    sound: "Sounds",
    login: "Open at Login",
    quit: "Quit flockbell",
};

pub fn words() -> &'static Words {
    if chinese() {
        &ZH
    } else {
        &EN
    }
}

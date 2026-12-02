mod colloquial;

pub use colloquial::{colloquial, out_of_ten};

#[derive(Clone, Copy)]
enum Word {
    Unit(u32),
    Teen(u32),
    Ten(u32),
    Hundred(u32),
    Hundreds,
    Thousand,
    Zero,
}

fn word(w: &str) -> Option<Word> {
    full(w)
        .or_else(|| {
            SWALLOWED.iter().find_map(|(heard, said)| {
                let stem = w.strip_suffix(heard)?;
                full(&format!("{stem}{said}"))
            })
        })
        .or_else(|| unsoftened(w))
}

fn unsoftened(w: &str) -> Option<Word> {
    let heard = sounded(w);
    let said = SOFT_INSIDE.iter().find(|said| sounded(said) == heard)?;
    full(said)
}

fn sounded(w: &str) -> String {
    w.replace('ь', "").replace("тд", "д").replace("тс", "с")
}

const SOFT_INSIDE: &[&str] = &[
    "пятьдесят",
    "шестьдесят",
    "семьдесят",
    "восемьдесят",
    "пятьсот",
    "шестьсот",
    "семьсот",
    "восемьсот",
    "девятьсот",
];

const SWALLOWED: &[(&str, &str)] = &[
    ("тцать", "дцать"),
    ("ццать", "дцать"),
    ("цать", "дцать"),
    ("ьсят", "ьдесят"),
    ("сят", "ьдесят"),
];

fn full(w: &str) -> Option<Word> {
    let v = match w {
        "ноль" | "нуль" | "ноля" | "нуля" | "zero" => return Some(Word::Zero),
        "один" | "одна" | "одно" | "одну" | "одного" | "одной" | "one" => {
            Word::Unit(1)
        }
        "два" | "две" | "двух" | "two" => Word::Unit(2),
        "три" | "трех" | "three" => Word::Unit(3),
        "четыре" | "четырех" | "four" => Word::Unit(4),
        "пять" | "пяти" | "five" => Word::Unit(5),
        "шесть" | "шести" | "six" => Word::Unit(6),
        "семь" | "семи" | "seven" => Word::Unit(7),
        "восемь" | "восьми" | "eight" => Word::Unit(8),
        "девять" | "девяти" | "nine" => Word::Unit(9),
        "десять" | "десяти" | "ten" => Word::Teen(10),
        "одиннадцать" | "одинадцать" | "eleven" => Word::Teen(11),
        "двенадцать" | "twelve" => Word::Teen(12),
        "тринадцать" | "thirteen" => Word::Teen(13),
        "четырнадцать" | "fourteen" => Word::Teen(14),
        "пятнадцать" | "fifteen" => Word::Teen(15),
        "шестнадцать" | "шеснадцать" | "sixteen" => Word::Teen(16),
        "семнадцать" | "seventeen" => Word::Teen(17),
        "восемнадцать" | "eighteen" => Word::Teen(18),
        "девятнадцать" | "nineteen" => Word::Teen(19),
        "двадцать" | "двадцати" | "twenty" => Word::Ten(20),
        "тридцать" | "тридцати" | "thirty" => Word::Ten(30),
        "сорок" | "сорока" | "forty" => Word::Ten(40),
        "пятьдесят" | "пятидесяти" | "fifty" => Word::Ten(50),
        "шестьдесят" | "шестидесяти" | "sixty" => Word::Ten(60),
        "семьдесят" | "семидесяти" | "seventy" => Word::Ten(70),
        "восемьдесят" | "восьмидесяти" | "eighty" => Word::Ten(80),
        "девяносто" | "девяноста" | "ninety" => Word::Ten(90),
        "сто" | "ста" => Word::Hundred(100),
        "hundred" => Word::Hundreds,
        "двести" | "двухсот" => Word::Hundred(200),
        "триста" | "трехсот" => Word::Hundred(300),
        "четыреста" | "четырехсот" => Word::Hundred(400),
        "пятьсот" | "пятисот" => Word::Hundred(500),
        "шестьсот" | "шестисот" => Word::Hundred(600),
        "семьсот" | "семисот" => Word::Hundred(700),
        "восемьсот" | "восьмисот" => Word::Hundred(800),
        "девятьсот" | "девятисот" => Word::Hundred(900),
        "тысяча" | "тысячу" | "тысячи" | "тысяч" | "тыща" | "тыщу" | "тыщи" | "тыщ"
        | "thousand" => Word::Thousand,
        _ => return None,
    };
    Some(v)
}

fn spelled_english(w: &str) -> Option<u32> {
    match w {
        "ван" => Some(1),
        "ту" => Some(2),
        "фри" => Some(3),
        "фор" => Some(4),
        "файв" => Some(5),
        "сикс" => Some(6),
        "севен" => Some(7),
        "эйт" => Some(8),
        "найн" => Some(9),
        "тен" => Some(10),
        "твенти" => Some(20),
        "сёрти" | "тёрти" | "серти" | "терти" => Some(30),
        "форти" => Some(40),
        "фифти" => Some(50),
        "сиксти" => Some(60),
        "севенти" => Some(70),
        "эйти" => Some(80),
        "найнти" => Some(90),
        _ => None,
    }
}

struct Acc {
    total: u32,
    cur: u32,
    open: bool,
    said: bool,
}

impl Acc {
    fn new() -> Acc {
        Acc {
            total: 0,
            cur: 0,
            open: false,
            said: false,
        }
    }

    fn accept(&mut self, w: Word) -> bool {
        let tail = self.cur % 100;
        let ok = match w {
            Word::Zero => !self.open,
            Word::Unit(_) => tail == 0 || (tail >= 20 && tail.is_multiple_of(10)),
            Word::Teen(_) | Word::Ten(_) => tail == 0,
            Word::Hundred(_) => self.cur == 0,
            Word::Hundreds => self.cur < 10,
            Word::Thousand => self.cur > 0 || !self.open,
        };
        if !ok {
            return false;
        }
        match w {
            Word::Zero => {}
            Word::Unit(n) | Word::Teen(n) | Word::Ten(n) | Word::Hundred(n) => self.cur += n,
            Word::Hundreds => self.cur = self.cur.max(1) * 100,
            Word::Thousand => {
                self.total += self.cur.max(1) * 1000;
                self.cur = 0;
            }
        }
        self.open = true;
        true
    }

    fn value(&self) -> u32 {
        self.total + self.cur
    }

    fn close(&mut self, out: &mut Vec<String>) {
        if self.open {
            out.push(self.value().to_string());
        }
        *self = Acc::new();
    }
}

pub fn merge(tokens: &[String], spelled: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut acc = Acc::new();
    for t in tokens {
        let said = word(t).or_else(|| english(t).filter(|_| spelled));
        let Some(part) = said.or_else(|| written(t)) else {
            acc.close(&mut out);
            out.push(t.clone());
            continue;
        };
        let joins = (said.is_some() || acc.said) && acc.accept(part);
        if !joins {
            acc.close(&mut out);
            acc.accept(part);
        }
        acc.said |= said.is_some();
    }
    acc.close(&mut out);
    out
}

fn english(w: &str) -> Option<Word> {
    spelled_english(w).map(|n| match n {
        20.. => Word::Ten(n),
        10.. => Word::Teen(n),
        _ => Word::Unit(n),
    })
}

fn written(w: &str) -> Option<Word> {
    let n = value(w).filter(|n| n.to_string() == w)?;
    match n {
        1..=9 => Some(Word::Unit(n)),
        10..=19 => Some(Word::Teen(n)),
        20..=99 if n % 10 == 0 => Some(Word::Ten(n)),
        100..=999 if n % 100 == 0 => Some(Word::Hundred(n)),
        _ => None,
    }
}

pub fn is_number(w: &str) -> bool {
    !w.is_empty() && w.chars().all(|c| c.is_ascii_digit())
}

pub fn value(w: &str) -> Option<u32> {
    if is_number(w) { w.parse().ok() } else { None }
}

pub fn clock(w: &str) -> Option<u32> {
    if !w.contains(':') {
        return None;
    }
    let mut total = 0;
    for part in w.split(':') {
        total = total * 60 + part.parse::<u32>().ok()?;
    }
    Some(total)
}

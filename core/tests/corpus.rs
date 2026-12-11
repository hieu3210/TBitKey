//! Round trip over a word list: for every word and every method, the keys
//! that should type it (`to_raw`) must give the word back.

use tbitkey_core::engine::to_raw;
use tbitkey_core::{type_text, Config, InputMethod};

const WORDS: &str = "
a à ả ã á ạ ăn ằm ẵng ắt ặc âm ấy ầu bà bé bể bì bò bố bờ bụ bữa ca cá cả cạnh cách
chào chúng chưa chuyện chiều chính chương cũng của cuộc cười cứu cần cầu có công
da dạ dài dân dẫn dưới dừng dịch duyên đã đang đâu đấy đây để đều đến đi điều điện
định đó đối đơn đúng được đường gà gần gặp ghế ghi gì gia giá giải giờ giữ giúp
giường gió hà hai hãy hành hiện hiểu hình họ học hỏi hoa hòa hoàn hoạt hoặc hồ
hơn hướng hứa khi khó khỏe khoảng không khu khuya khuyên khuỷu kể kém kia kiểm
kính là lại làm lắm lên lời lòng lớn luật lúc lượng lựa mà mai mãi mẹ mình mỗi
mới một mua muốn mười mưa năm nào này nên nếu ngày nghe nghĩ nghiên ngoài ngoằn
người ngưỡng nhà nhanh nhất nhiều nhỏ như những nói nơi nước nữa ông phải phát
phía phòng phố phương quá quan quả quên quốc quyền quý quỳnh ra rằng rất riêng
rồi rượu sau sách sẽ sinh sóng sống sức sự tác tại tạo tâm tên thành thấy thế
thì thích thiên thoải thời thuở thuyết thủy thương tiếng tiền tìm tình toàn
tốt trăm trên trong trước trường tuổi tuyệt từ tự uống vào văn vẫn về việc
viết vừa vui với xa xanh xem xin xong xuân xuất yên yêu ước ưu oái ngoẹo
khuếch huỳnh quýt tuýp oẳn hoắc soạn thoáng loay xoong boong
";

fn roundtrip(method: InputMethod, modern: bool) {
    let cfg = Config {
        input_method: method,
        modern_tone: modern,
        ..Config::default()
    };
    let mut failed = Vec::new();
    for w in WORDS.split_whitespace() {
        for word in [w.to_string(), w.to_uppercase(), capitalize(w)] {
            // The trailing space ends the word, which runs the end-of-word check.
            let mut keys: String = to_raw(&word, method).into_iter().collect();
            keys.push(' ');
            let word = format!("{word} ");
            let got = type_text(&keys, &cfg);
            if got != word {
                failed.push(format!("{word} ← {keys:?} gave {got:?}"));
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{method:?}: {} failures\n{}",
        failed.len(),
        failed.join("\n")
    );
}

/// English words typed in Telex must come out unchanged once the word ends.
const ENGLISH: &str = "
user users issue queue value true blue sue due cue clue window windows class string
return status zoom text google facebook github email file folder test code docker
server client query request response update import export public private static
void int float double boolean array list map set get put post delete null undefined
class pass less guess process address success was test best last cost trust toast
function const let async await yield break continue default switch case
";

#[test]
fn english_words_survive_telex() {
    let cfg = Config::default();
    let mut failed = Vec::new();
    for w in ENGLISH.split_whitespace() {
        let got = type_text(&format!("{w} "), &cfg);
        if got != format!("{w} ") {
            failed.push(format!("{w} gave {got:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// Key sequences that Vietnamese typists really use must still give Vietnamese,
/// even when they spell an English word.
#[test]
fn vietnamese_sequences_win_over_english() {
    let cfg = Config::default();
    for (keys, want) in [
        ("as ", "á "),
        ("cars ", "cá "),
        ("thus ", "thú "),
        ("sex ", "sẽ "),
        ("var ", "vả "),
        ("max ", "mã "),
        ("chaos ", "cháo "),
        ("tets ", "tét "),
        ("buss ", "bus "),
    ] {
        assert_eq!(type_text(keys, &cfg), want, "{keys:?}");
    }
}

fn capitalize(w: &str) -> String {
    let mut c = w.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

#[test]
fn corpus_telex() {
    roundtrip(InputMethod::Telex, false);
}

#[test]
fn corpus_simple_telex() {
    roundtrip(InputMethod::SimpleTelex, false);
}

#[test]
fn corpus_vni() {
    roundtrip(InputMethod::Vni, false);
}

#[test]
fn corpus_viqr() {
    roundtrip(InputMethod::Viqr, false);
}

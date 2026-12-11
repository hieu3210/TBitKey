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
            let keys: String = to_raw(&word, method).into_iter().collect();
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

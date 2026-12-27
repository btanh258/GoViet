# Dữ liệu ngôn ngữ

Bộ nhận diện có 6.467 mục khác nhau. Trong đó 3.111 mục bổ sung ở [supplement.txt](../telex/src/supplement.txt) giúp nhận diện cách viết, không tham gia xếp hạng tần suất. Danh sách bổ sung được tách, chuẩn hóa và lọc từ Wiktionary tiếng Việt qua [Nối từ tiếng Việt](https://github.com/banhmi-collab/noi-tu-tieng-viet), chia sẻ theo [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Xem nguồn và phiên bản dữ liệu trong [Nguồn dữ liệu](../dist/Nguon-du-lieu.txt) và cách tạo lại bằng Rust trong [tools/lexicon.rs](../tools/lexicon.rs).

Mô hình thống kê trong `telex/src/lex.bin` và `context.bin` dùng 3.356 mục từ, 15.134 cụm hai từ và 6.850 cụm ba từ. Xếp hạng dựa trên tần suất và tối đa hai từ trước đó. Các quy tắc trong `smart.rs` xử lý lỗi thường gặp, đảo phím và một số trường hợp nhập nhằng. Mô hình nền không huấn luyện lại từ nội dung người dùng. Không bảo đảm khôi phục đúng mọi câu thiếu dấu.

Dữ liệu tổng hợp từ [Tatoeba](https://tatoeba.org/en/downloads) theo [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/) và mẫu hội thoại riêng trong `tools/conversation.txt`. [Danh sách tác giả và nguồn](../dist/Nguon-du-lieu.txt) cần được gửi kèm bản chạy. Đã có sẵn các tệp mô hình để biên dịch offline.

Để tạo lại mô hình, giải nén tệp TSV có thông tin tác giả ghi trong tệp nguồn, chuẩn hóa Unicode NFC và lưu ở `target/vie.tsv`. Từ thư mục dự án, chạy `rustc --edition=2021 -O tools/train.rs -o target/train.exe` và `target/train.exe target/vie.tsv`. Bản xuất tuần 26/12/2026 có SHA-256 `FE7BAA395AAC3C5930E5D8AFA7F05790E6E647AF3EDC2ACC84E75EC3B49E6563` trước khi giải nén. Dữ liệu xuất tuần khác có thể cho kết quả khác.

[Trở về Gõ Việt](../README.md)

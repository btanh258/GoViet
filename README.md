# Gõ Việt Portable

Bộ gõ **Telex và VNI cho Windows x64**. Chạy trực tiếp từ một tệp EXE, xử lý tiếng Việt trên máy và chuyển nhanh giữa tiếng Việt và tiếng Anh bằng <kbd>Alt</kbd> + <kbd>Z</kbd>.

**[Tải GoViet.exe](https://github.com/btanh258/GoViet/releases/latest/download/GoViet.exe)** · [Bản ZIP kèm hướng dẫn](https://github.com/btanh258/GoViet/releases/download/v2.0.11/GoViet-2.0.11-Portable.zip) · [Có gì mới trong 2.0.11](https://github.com/btanh258/GoViet/releases/tag/v2.0.11) · [English](docs/english.md)

| Thu lá vàng · Sáng | Giáng sinh · Tối |
| :---: | :---: |
| ![Gõ thử trên nền lá vàng ven hồ](docs/preview.png) | ![Gõ thử với những mái nhà dưới tuyết](docs/giang-sinh-dark.png) |

[Xem sáu chủ đề, menu chuột phải và biểu tượng V/E](docs/themes.md)

## Gõ tiếng Việt lần đầu

1. Lưu `GoViet.exe` vào thư mục bạn có quyền ghi rồi mở tệp. Nếu tải ZIP, hãy giải nén trước.
2. Trong **Gõ thử**, chọn **Telex** hoặc **VNI**, chọn **Tiếng Việt** và bật **Bộ gõ** để gõ trong ứng dụng khác. Khi tắt công tắc này, bạn vẫn có thể gõ thử và sao chép trong cửa sổ Gõ Việt.
3. Mở Notepad và thử một trong hai cách sau.

| Kiểu gõ | Phím cần gõ | Kết quả |
| --- | --- | --- |
| Telex | `Tieengs Vieetj` | Tiếng Việt |
| VNI | `Tie61ng Vie65t` | Tiếng Việt |

Nếu chữ chưa có dấu, nhấn <kbd>Win</kbd> + <kbd>Space</kbd> để chọn **ENG (US)**, kiểm tra biểu tượng **V** và tạm tắt các bộ gõ khác. Gõ Việt dùng ENG (US) trong phiên hiện tại và giữ nguyên bàn phím mặc định của Windows.

## Điều khiển từ khay hệ thống

| Thao tác | Kết quả |
| --- | --- |
| Bấm **X** | Giữ bản nháp và thu cửa sổ xuống khay |
| Nhấp một lần vào **V** hoặc **E** | Đổi giữa tiếng Việt và tiếng Anh |
| Nhấp đúp | Mở lại cửa sổ |
| Bấm chuột phải | Bật hoặc tắt các hỗ trợ gõ, mở Cài đặt, cập nhật hoặc thoát |

Trong **Gõ thử**, nút **Hỗ trợ gõ** có biểu tượng bàn phím và mở **Cài đặt → Nhập liệu**. Nút **Hệ thống** mở **Cài đặt → Hệ thống** để chọn khởi động cùng Windows và quyền quản trị. Bạn có thể dùng quyền thường. Khi cần gõ trong cửa sổ chạy quyền quản trị, Gõ Việt có thể cần cùng mức quyền.

## Sửa chữ và gõ nhanh

- **Đổi dấu trên từ đã gõ.** Trong ô nhập tương thích, nhấp vào `Ảnh` rồi nhấn `s` (Telex) hoặc `1` (VNI) để được `Ánh`. Backspace gỡ từng lớp dấu, chẳng hạn `đấy → đây → đay → day`.
- **Mã chữ và số.** Trong VNI, gõ `O6 A1` rồi nhấn Space để được “Ô A1”. Gõ Việt cũng giữ mã trong `giấy A4` (VNI) và `ô AX8` (Telex). Khi đứng riêng trong VNI, `A1` vẫn cho “Á”. Để viết mã A1 ở chỗ khác, gõ `A11`.
- **Giữ đúng nghĩa khi gõ.** Gõ Việt giữ nguyên `cảm xúc tích cực`, `cảnh sát nhập cuộc` và `đường may tinh tế` khi bật sửa chính tả và tự thêm dấu. Với cụm không dấu như `tren ban` và `may tinh`, bộ gõ vẫn có thể thêm dấu thành `trên bàn` và `máy tính`.
- **Gõ xen tiếng Anh.** Trong Telex, gõ `theem theme` rồi nhấn Space để được `thêm theme`. Gõ `theem theem` để viết `thêm thêm`. Nhấn Backspace ngay sau Space để hoàn tác.
- **Tên tệp và email.** Với Telex, hãy gõ hết `test_case.docx` hoặc `test+dev@example.com` rồi nhấn Space. Gõ Việt đợi phần mở rộng hoặc ký tự `@` để phân biệt `test` với `tét`. Nếu từ có hai cách hiểu, nhấn Esc ngay sau từ để giữ phím gốc.
- **Đổi tên tệp bằng F2.** Với phím mặc định, Esc lần đầu trả `Việt` về `Vieetj` hoặc `Vie65t`. Esc lần hai hủy đổi tên. Nếu chữ đang ở dạng gốc, Esc hủy ngay.
- **Chỉnh theo thói quen.** Mở **Nhập liệu** để chọn sửa chính tả, tự thêm dấu hoặc tự viết hoa đầu câu. Đổi tổ hợp phím trong **Phím tắt**. Nhấn F1 để xem ví dụ trong **Hướng dẫn**.

<details>
<summary><strong>Tạo, sửa và chuyển bảng gõ tắt</strong></summary>

Trong **Gõ tắt**, bật tính năng rồi chọn **+ Thêm**. Nhập mã `dc`, nội dung `được` rồi bấm **Áp dụng**. Mã gồm 1–16 chữ cái. Nội dung thay thế dài tối đa 60 ký tự.

- Gõ mã rồi nhấn Space, dấu câu hoặc Enter. Enter thay mã trước khi gửi hoặc xuống dòng, không thêm khoảng trắng. Backspace ngay sau Space sẽ lấy lại mã.
- `dc` và `đc` là hai mã khác nhau. `Đc` và `đc` dùng chung một mã. Để nhập `đc` trong bảng, gõ `ddc` (Telex) hoặc `d9c` (VNI). Chế độ E giữ nguyên phím gõ.
- Khi có cả `đc` và `ddc`, Gõ Việt ưu tiên chữ đang hiện là `đc`. Nếu thiếu `đc`, mã phím `ddc` vẫn hoạt động.
- Bấm một dòng để sửa, bấm tiêu đề cột để sắp xếp. Tìm theo mã hoặc nội dung, có dấu hay không dấu. Dùng thùng rác để xem và xác nhận xóa.
- **Xuất** lưu toàn bộ bảng, kể cả khi đang lọc. **Nhập** thay bảng hiện có sau khi xác nhận. Dùng TXT UTF-8, mỗi dòng một `mã=nội dung`. [Xem bảng mẫu](dist/Go-tat-mau.txt).

</details>

## Giao diện theo mùa

Mở **Cài đặt → Giao diện → Chủ đề**. Mặc định, Gõ Việt dùng ngày trên máy để đổi chủ đề vào ngày 1 của các tháng lẻ. Bạn cũng có thể giữ cố định một chủ đề và chọn **Sáng**, **Tối** hoặc **Theo hệ thống**. Đổi ngôn ngữ giao diện vẫn giữ chế độ gõ V/E.

| Tháng | Chủ đề | Tháng | Chủ đề |
| --- | --- | --- | --- |
| 1–2 | Tết Việt | 7–8 | Thu lá vàng |
| 3–4 | Hoa ban Tây Bắc | 9–10 | Trung thu |
| 5–6 | Biển mùa hè | 11–12 | Giáng sinh |

## Cập nhật, sao lưu và chuyển máy

- **Cập nhật.** Bấm chuột phải vào biểu tượng ở khay rồi chọn **Cập nhật**. Ứng dụng lấy bản mới hơn từ GitHub, kiểm tra SHA-256 và giữ bản nháp cùng thiết lập. Nếu tải thủ công, bạn có thể [đối chiếu SHA-256](https://github.com/btanh258/GoViet/releases/latest/download/SHA256SUMS.sha256).
- **Chuyển máy.** Vào **Cài đặt → Dữ liệu và phiên bản → Sao lưu tất cả**. Mang `GoViet.exe` và `GoViet.gvbackup` sang máy mới rồi chọn **Khôi phục**. Tệp chứa thiết lập, phím tắt và bảng gõ tắt. Hãy lưu riêng bản nháp trước khi thoát.
- **Sao lưu tự động** mặc định tắt. Khi bật, ứng dụng ghi lại cùng tệp `GoViet.gvbackup` sau thay đổi và trước khi cập nhật. Tệp được nén và **không mã hóa**. Hãy chọn thư mục riêng tư. Tệp `.gvbackup` có tên cũ vẫn khôi phục được.
- **Ngừng sử dụng.** Tắt **Khởi động cùng Windows** nếu đã bật. Chọn **Xóa thiết lập** nếu muốn xóa cấu hình, phím tắt và bảng gõ tắt. Sau đó chọn **Thoát ứng dụng** ở khay và xóa tệp EXE.

## Dữ liệu và quyền riêng tư

Gõ Việt lưu thiết lập theo tài khoản Windows tại `HKCU\Software\GoViet`. Để sửa từ cũ, ứng dụng có thể đọc một đoạn văn bản quanh con trỏ qua API của Windows và xử lý tại máy. Thao tác này không dùng clipboard. Nếu ô nhập hạn chế truy cập hoặc phản hồi chậm, hãy chọn từ rồi gõ lại.

## Mã nguồn và tài liệu

Gõ Việt dùng Rust và Win32. Với Rust MSVC x64 và Windows SDK, chạy `cargo build --release --locked` từ thư mục gốc để tạo `target/release/goviet.exe`.

- [Ứng dụng Windows](src/) · [Bộ xử lý Telex và VNI](telex/) · [Biên dịch và kiểm thử](TESTING.md)
- [Hướng dẫn tiếng Việt](dist/Huong-dan.txt) · [English guide](docs/english.md) · [Báo lỗi](https://github.com/btanh258/GoViet/issues/new)
- [Mô hình và cách tạo dữ liệu](docs/data.md) · [Tác giả và giấy phép dữ liệu](dist/Nguon-du-lieu.txt)

Dữ liệu ngôn ngữ có đóng góp từ [Tatoeba](https://tatoeba.org/en/downloads) theo [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/) và Wiktionary tiếng Việt qua [Nối từ tiếng Việt](https://github.com/banhmi-collab/noi-tu-tieng-viet) theo [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Khi phân phối lại, hãy gửi kèm [Nguon-du-lieu.txt](dist/Nguon-du-lieu.txt).

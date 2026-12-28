# Gõ Việt Portable 2.1.8 cho Windows x64

[Hướng dẫn sử dụng](dist/Huong-dan.txt) · [English guide](dist/Guide-English.txt)

## Kiểm thử bản 2.1.8

Kết quả trên Windows x64 khi chuẩn bị phát hành, chạy tuần tự với Cargo.lock của dự án.

| Nhóm | Debug | Release |
| --- | ---: | ---: |
| Ứng dụng Windows | 143 đạt | 143 đạt |
| Thư viện xử lý Telex, VNI và ngữ cảnh | 42 đạt | 42 đạt |
| Tổng số bài mặc định | **185 đạt, 0 lỗi** | **185 đạt, 0 lỗi** |

Hai cấu hình chạy cùng 185 bài. Các bài kiểm tra cả trường hợp cần đổi dấu và trường hợp phải giữ nguyên chữ, thao tác trên điều khiển Win32, góc menu khi rê chuột, thay đổi DPI, sao lưu và xử lý lỗi cập nhật. Rustfmt và Clippy với `-D warnings` đều đạt.

**Mười hai bài cần điều kiện riêng** nằm ngoài tổng trên. Trước khi phát hành, năm bài đo hiệu năng, hai bài kiểm tra bảng gõ tắt và tệp sao lưu mẫu, cùng bài chuyển phiên đều đạt trên Release. Bốn bài còn lại cần bản công khai trên GitHub, PowerPoint, Explorer hoặc Task Scheduler.

### Chuyển phiên khi cập nhật lên 2.1.8

- Bản 2.1.7 dùng chung lớp cửa sổ với 2.1.6. Khi cửa sổ này còn mở, chương trình mới có thể thoát trước khi gửi tín hiệu `READY`. Tên lớp và tiêu đề nay được tạo từ phiên bản trong Cargo. Bài mặc định `release_window_matches_package_version` kiểm tra cả hai giá trị mỗi khi chạy bộ kiểm thử.
- Bài `release_handoff` chạy riêng hai lần với tệp EXE 2.1.6 và 2.1.7. Trong thư mục tạm, bộ kiểm thử đóng vai bên gửi, giữ lớp cửa sổ trước đó hiện diện, thay tệp và chạy chính EXE 2.1.8. Bản mới xác minh bản nháp 4.000 dòng và vùng chọn trước khi báo sẵn sàng. Bài thử kiểm tra phản hồi hoàn tất, trạng thái ẩn, đường dẫn tiến trình và việc dọn tệp khôi phục sau khi hết khóa.
- Bài này không thao tác trên bản đang dùng. Việc tải từ GitHub và so sánh từng byte với tệp phát hành được kiểm tra riêng bằng `updater::tests::published`. Trước mỗi lần phát hành, cần kiểm tra chuyển phiên với bản công khai gần nhất, kể cả khi bài tải xuống đã đạt.

### Chữ đầu ô mới và phím đặt dấu trong 2.1.7

- Thử 32 tổ hợp sau khi gõ “dấu” rồi chuyển sang ô trống. Kiểm tra ngay sau phím `t` hoặc `T` và sau khi gõ tiếp “a đi cùng nhau”. Thử cả Telex và VNI, bật và tắt Gõ liền, có và chưa có tín hiệu chuyển ô, với dữ liệu mới hoặc dữ liệu vẫn trỏ về ô trước.
- Mô phỏng 15.136 tổ hợp khi ô thay đổi mà Windows chưa báo. Duyệt các đoạn phím của câu “Tôi đang gõ thử đây xem có mất c” trong cả hai kiểu gõ, thay đổi cách viết hoa và chế độ gõ liền. Kiểm tra thêm trên EDIT thật khi nội dung bị xóa nhưng mã cửa sổ vẫn giữ nguyên.
- Kiểm tra 216 tổ hợp phụ âm theo sau các từ như “dấu”, “lại”, “tối”, “đời”. Kiểm tra riêng các từ cần chuyển dấu khi thêm phụ âm như “hoát”, “loét”, “tuýt” và “hoàn”.
- Kiểm tra gõ liên tục `taij laij tiengse tieengs Vieetj daaus` và chuỗi VNI tương ứng. Bài thử sẽ thất bại nếu việc đặt dấu trong những câu thử phải chờ ứng dụng trả lời. Khi có dấu hiệu đổi ô hoặc tạm dừng giữa từ, Gõ Việt có thể cần xác minh phần chữ sắp sửa. Nếu xác minh không kịp, một lần chuyển dấu có thể bị bỏ qua.
- Bài `bench_edit_guard` dùng 34.800 phím trên EDIT thật, kiểm tra cả kết quả “Tôi đang gõ Tiếng Việt”. Bài `bench_hosted_composition` dùng 870.000 phím mô phỏng. Thời gian trung vị tính theo phím trong một lượt Release của 2.1.7 lần lượt là 45,844 µs và 174 ns. Kết quả phụ thuộc tải máy và không đo độ trễ hiển thị trong ứng dụng khác.

### Giữ âm tiết và chuyển ô nhập trong 2.1.6

- Mô phỏng Windows báo lại tiêu điểm giữa từng cặp phím trong `tiengse`, `tieengs`, `ddang`, `exxe`, `tieng61` và `go4`. Kiểm tra khi bật và tắt Gõ liền có dấu. Thử thêm 1.000 vòng với hai thông báo đến dồn và kết quả xác minh hết hạn.
- Thử 40 tổ hợp chuyển từ “đang đi chơi ở trươ” sang “Ta cùng nhau” trong Telex và VNI. Kiểm tra cả trường hợp đổi cửa sổ, đổi ô trong cùng cửa sổ, điều hướng, mất thông báo và kết quả cũ đến sau phím mới.
- Kiểm tra qua UI Automation trên hai ô RichEdit thật của Windows có cùng cửa sổ cha và cùng chữ trước con trỏ. Kiểm tra vị trí đầu ô, vùng bôi đen và ký tự khác dấu. Khi Windows báo lại tiêu điểm, bộ gõ chỉ nối lại âm tiết đã xác minh trong vòng 1,2 giây kể từ phím trước. Giới hạn này không áp dụng khi chỉ dừng gõ mà không có thông báo đổi tiêu điểm.
- Kiểm tra thu xuống khay và mở lại, giữ bản nháp, vùng chọn và các thay đổi chưa lưu. Kiểm tra phản hồi lỗi và giới hạn dữ liệu của tiến trình kiểm tra phiên bản.
- Bài `bench_hosted_composition` đo 870.000 phím mô phỏng khi ô nhập đã được xác nhận. Kết quả không gồm thời gian phản hồi của Windows hoặc ứng dụng đích. Chưa tái hiện trực tiếp hiện tượng mất dấu ngẫu nhiên trong Codex khi máy bận. Nếu xác minh đến trễ, bộ gõ vẫn có thể bỏ sót dấu.

### Khôi phục vùng chọn và menu khay trong 2.1.5

- Mô phỏng vùng chọn một từ kèm khoảng trắng trong Gõ thử, EDIT và RichEdit qua UI Automation. Kiểm tra cả Telex và VNI, dấu cách thường, khoảng trắng không ngắt và vị trí con trỏ sau khi hoàn tác trong Gõ thử. Bỏ qua vùng chọn có nhiều từ, tab hoặc dấu xuống dòng.
- Đối chiếu thứ tự năm mục trong menu với vị trí các hàng ở trang Nhập liệu. Bật và tắt từng mục từ khay, kiểm tra cờ đã lưu, dấu báo và trạng thái ẩn của cửa sổ.
- Kiểm tra vùng bấm mở rộng 8 đơn vị mỗi bên ở Gõ thử, Gõ tắt và ba trang cài đặt có công tắc, kể cả sau khi chuyển trang.

### Biểu tượng khay hệ thống từ bản 2.1.4

- Kiểm tra độ đối xứng của V và E ở 16, 20, 24, 32, 40, 48 và 64 px cho sáu chủ đề, cả sáng lẫn tối. [Ảnh đối chiếu](docs/tray.png) dùng biểu tượng Windows ở bốn cỡ đầu tiên.
- Kiểm tra biểu tượng gửi tới khay tách biệt với biểu tượng cửa sổ. Mô phỏng Explorer khởi động lại, đổi chế độ V/E và kiểm tra việc giải phóng biểu tượng cũ qua 120 lần chuyển đổi.

### Hồi quy Telex từ bản 2.1.3

- Thử cả năm cặp `ss`, `ff`, `rr`, `xx`, `jj` với chữ thường và chữ hoa, bật và tắt Gõ liền có dấu. Kiểm tra chữ hiển thị sau mỗi phím, khôi phục bằng Esc và hoàn tác bằng Backspace.
- Kiểm tra `exxe` → `exe`, `file.exxe` → `file.exe` và `test.exxe` → `test.exe` sau dấu cách hoặc Enter. Gõ riêng `exe` trong Telex vẫn cho `ễ`.
- Kiểm tra tên riêng, từ có phụ âm kép, email, đường dẫn, thứ tự ưu tiên mã gõ tắt và VNI. Thử trên ô Gõ thử và điều khiển đổi tên tệp Win32 với dữ liệu mẫu.

Danh sách bên dưới là hướng dẫn thử thủ công. Một số bài tự động mô phỏng ô nhập và vùng chọn. Cần kiểm tra trực tiếp trên ứng dụng đích để đánh giá tương thích với từng phiên bản.

## Các trường hợp cần thử

| Nơi thử | Thao tác | Kết quả mong đợi |
| --- | --- | --- |
| VNI và mã ô | Gõ “O6 A1 ”, nhấn Backspace rồi thử “A1 ” ở đầu dòng | Hiện “Ô A1 ” khi hết từ, hoàn tác về “Ô Á”. Riêng “A1 ” vẫn thành “Á ” |
| Tên riêng và địa chỉ | Thử “định lý Viète”, “www.example.org?lang=vi”, “test@example.org” và “áo vest” | Giữ dấu trong tên riêng, không đổi chữ hoặc tự viết hoa tham số của URL. “bánh tét” và “vét sạch” vẫn đúng |
| Tự sửa theo ngữ cảnh | Thử Telex và VNI, bật và tắt Gõ liền có dấu. Nhấn Space sau từ thứ hai, gõ tiếp rồi thử với dấu câu | Giữ “trên ban công”, “lịch sử lý luận”, “có sẵn sàn gỗ”, “đường may tinh tế” và “hay sao”. Khi bật tự thêm dấu, “xin chao ban” vẫn thành “xin chào bạn” |
| Cụm từ dễ sửa nhầm | Thử cả hai kiểu gõ với “cảm xúc tích cực”, “cảnh sát nhập cuộc”, “dựng sẵn sàn gỗ”. Sau đó gõ “đã sẵn sàn” và nhấn Space | Ba cụm đầu giữ nguyên. Khi bật sửa chính tả, cụm cuối thành “đã sẵn sàng”. Backspace hoàn tác |
| Mã và tên tệp | Thử “ô AX8”, “test_case.docx”, “test+dev@example.com” trong Telex và “giấy A4” trong VNI. Nhấn Space sau mỗi cụm | Giữ nguyên mã và tên. Telex vẫn cho “bánh tét” và VNI vẫn chuyển A4 đứng riêng thành Ã |
| Câu trích dẫn | Bật viết hoa, gõ An hỏi “Sao?” rồi đi. Tiếp theo gõ một câu hỏi đứng riêng | Từ “rồi” giữ chữ thường. Chữ đầu câu tiếp theo viết hoa |
| Telex xen tiếng Anh | Gõ “tour”, “inbox”, “unit test”, “git reset”, “https://example.org/hoso/” rồi nhấn Space. Bật Gõ liền có dấu và thử “soon soong soongs” | Giữ các từ tiếng Anh và đường dẫn. Dòng cuối thành “soon sông sống” |
| Menu khay | Bấm phải biểu tượng V/E, dùng ↓ hai lần rồi Enter. Mở lại và bấm Esc | Cả bốn góc đều mượt trên nền sáng và tối, đổi trạng thái Gõ tắt đúng một lần. Chỉ mục đang bật có biểu tượng mùa ở bên phải. Esc đóng menu và giữ nguyên thiết lập |
| Viền menu khay | Mở menu sát mép màn hình ở mức thu phóng 100%, 125%, 150% và 200%. Rê chuột qua dòng đầu và cuối, bấm ra ngoài rồi mở lại | Vùng sáng bám sát đường bo, không có vệt trắng ở góc trên. Bóng biến mất khi đóng |
| Giao diện | Chọn Theo mùa rồi lần lượt sáu chủ đề ở chế độ sáng, tối và theo Windows. Gõ một ký tự rồi xóa hết | Màu menu và cửa sổ đồng bộ. Tranh vẫn hiện bên dưới chữ và trở về toàn cảnh khi xóa. Nội dung và chế độ gõ được giữ nguyên |
| Chuyển màn hình | Bôi đen một phần bản nháp, kéo cửa sổ sang màn hình có DPI khác rồi quay lại | Cửa sổ nằm trong vùng làm việc, giữ chữ và vùng chọn |
| Bảng gõ tắt | Rê qua dòng cuối, cuộn và nhấn nút xóa rồi hủy | Nút xóa đi theo đúng dòng, thanh cuộn nằm gọn trong bảng, dữ liệu không đổi |
| Mép tranh | Ở 100%, 125%, 150% và 200%, xem mép phải bãi cát và tuyết trong Cài đặt. Mở Hoa ban Tây Bắc, kiểm tra dãy núi đầu cửa sổ và menu khay | Màu tranh phủ tới mép bo góc. Không có đường dọc trong vùng chuyển màu hay sát cạnh phải |
| Tranh trong ô Gõ thử | Nhập một dòng, thêm dòng thứ hai, bôi đen, xóa và thử với dòng dài tự xuống hàng | Vùng có chữ giữ nền trơn, tranh dịu xuống phía dưới và trở về toàn cảnh khi ô trống. Đảo chiều nhanh không che chữ, không mất con trỏ và không làm đổi nội dung |
| Luồng gõ trên màn hình thử riêng | Mô phỏng mất kết nối ngay sau một nhịp kiểm tra và làm luồng gõ ngừng 1,01 giây, 1,15 giây hoặc lâu hơn | Tự nhận lại bàn phím và chuột khi chạy tiếp. Gõ được `gox` trong Telex và `go4` trong VNI thành `gõ` |
| Mất riêng bàn phím hoặc chuột | Ngắt từng kết nối trong bản thử khi thiết bị còn lại vẫn hoạt động | Tự khôi phục sau khoảng 6 đến 8 giây. Nếu Windows tạm từ chối thì thử lại ở nhịp kế tiếp |
| Nghỉ giữa từ | Gõ `a`, chờ 10 giây rồi nhấn `s` trong Telex | Vẫn được `á`. Khi chủ động tắt bộ gõ, máy ngủ rồi thức dậy cũng không tự bật lại |
| Telex với Gõ liền có dấu | Thử trong Gõ thử và ô soạn bên ngoài. Gõ `theem theme` rồi Space và Backspace. Thử lại với `theem theem`, `unit test` và `test` | Nhận `thêm theme`, sau Backspace là `thêm thêm`. Các trường hợp còn lại là `thêm thêm`, `unit test` và `tét` sau Space. Mã gõ tắt cá nhân được ưu tiên |
| Notepad | Nhập `Ảnh sao đêm cho con.` rồi nhấp giữa hoặc cuối `Ảnh`. Nhấn `s` trong Telex hoặc `1` trong VNI. | `Ánh sao đêm cho con.` và giữ vị trí con trỏ |
| Ô nhập hỗ trợ sửa từ cũ | Nhấp ngay sau `day`, bấm `d` rồi `a` trong Telex | `đây` |
| Ô nhập hỗ trợ vùng chọn | Bật Khôi phục từ đã chọn, chọn `éc`, nhấn Esc rồi Backspace | `esc` rồi `éc` |
| PowerPoint | Nhấp vào tiêu đề, nhấn Esc rồi F2 | Nhận nhập chữ khi có con trỏ, bỏ qua khi chỉ chọn khung, nhận lại sau F2 |
| Everything | Gõ `Gox Vieetj`, Space và Backspace | Gõ được dấu, chèn và xóa khoảng trắng |
| Desktop và File Explorer | Nhấn F2, nhập Vieetj hoặc Vie65t, nhấn Esc hai lần | Việt trở về phím gốc, sau đó hủy đổi tên. Với abc, một lần Esc hủy ngay. Đuôi tệp vẫn giữ nguyên |
| Codex | Thử `treen` trong ô trống sau khi vừa xóa bản nháp | `trên` hoặc `Trên` nếu bật tự viết hoa |
| Windows Search | Khi có đuôi gợi ý, gõ Banr, Gox trong Telex hoặc Go4 trong VNI | Bản, Gõ và Gõ |
| Edge, GitHub | Gõ ons khi có đuôi được chọn trên thanh địa chỉ, gox trong ô tìm kiếm | ón, gõ |
| Menu chuột phải ở khay | Kiểm tra ở cả hai ngôn ngữ và khi đổi kiểu gõ, giao diện, trạng thái bộ gõ | Chín mục theo thứ tự Mở Gõ Việt, Gõ tắt, Sửa chính tả, Tự thêm dấu, Tự viết hoa đầu câu, Gõ liền có dấu, Cài đặt, Cập nhật và Thoát ứng dụng |
| Khay hệ thống | Gán Alt + Shift để đổi V/E, bấm X, nhấn và thả hai phím, sau đó thử Alt + Shift + chữ | Đổi đúng một lần khi thả cả hai phím, tổ hợp ba phím không đổi chế độ |
| Ô trò chuyện | Thêm dc=được và đc=được. Nhập dc rồi Enter, Đc rồi Space rồi Backspace | Gửi được một lần, không kèm khoảng trắng. Được trở về Đc |
| Desktop | Thu nhỏ tất cả cửa sổ, gõ sa khi chưa chọn ô nhập | Không hiện ô soạn nổi của Gõ Việt |

## Tìm kiếm và chuyển tab

Ở Hướng dẫn và Gõ tắt, bấm vào kính lúp, mép và phần chữ của ô tìm. Thử \`tieengs\` trong Telex, \`tieng61\` trong VNI và \`hello\` trong chế độ tiếng Anh. Ẩn xuống khay, mở lại, tiếp tục nhập và xóa bộ lọc. Kiểm tra cả trường hợp chuyển sang Cài đặt khi một hàng gõ tắt còn thiếu nội dung.

Trong Gõ thử, đối chiếu biểu tượng bàn phím của Hỗ trợ gõ với Nhập liệu và biểu tượng máy tính của Hệ thống với mục Hệ thống. Kiểm tra cả hai chế độ sáng và tối. Bấm Hỗ trợ gõ để mở Cài đặt → Nhập liệu. Quay lại Gõ thử và bấm Hệ thống để mở Cài đặt → Hệ thống. Kiểm tra bản nháp, vùng chọn và từ khóa tìm trong Hướng dẫn được giữ nguyên. Mở trang này không tự bật quyền quản trị.

## Đối chiếu ảnh trên GitHub

Chạy bộ kiểm thử trên Windows trước khi lấy ảnh cho [README](README.md) và [bộ sưu tập chủ đề](docs/themes.md). Dùng ảnh từ dữ liệu thử để tránh đưa nội dung cá nhân lên GitHub. Kiểm tra số phiên bản, nhãn nút và ngôn ngữ trước khi đổi định dạng BMP sang PNG.

| Ảnh trong thư mục target | Nội dung |
| --- | --- |
| `season-{0..5}-{0..1}-0.bmp` | Từ Tết Việt đến Giáng sinh. Chỉ số thứ hai là 0 cho sáng, 1 cho tối. Chỉ số cuối là 0 cho V |
| `season-settings.bmp`, `settings-en.bmp` | Cài đặt giao diện tiếng Việt và tiếng Anh |
| `native-menu-light.bmp`, `native-menu.bmp` | Menu khay sáng và tối trên nền tương phản, ghép từ menu thật và lớp viền trong bài thử |
| `two-line-draft.bmp`, `delete-hover.bmp` | Tranh khi có hai dòng chữ và nút xóa của dòng gõ tắt dưới con trỏ |
| `tray-preview.bmp` | Biểu tượng V và E của sáu chủ đề ở bốn kích thước |

## Kiểm tra Hướng dẫn

Cả 10 mục phải hiện cùng lúc. Tìm “xoa tung lop dau”, “go lien co dau” và “doi ten tep”. Xóa từ khóa sau mỗi lần tìm và kiểm tra tất cả các dòng đã trở lại đúng vị trí. Lặp lại với từ khóa tương ứng ở giao diện tiếng Anh. Bài guide_fits_and_repaints_every_filtered_topic kiểm tra vị trí và thông báo vẽ lại.

## Kiểm tra sao lưu

Chọn một thư mục trống khi sao lưu thủ công. Bật tự động trong cùng thư mục, đổi ngôn ngữ và lưu một thiết lập. Chỉ có GoViet.gvbackup. Kiểm tra khôi phục với tệp cũ. Khi nâng cấp từ một đường dẫn cũ, ứng dụng phải giữ nguyên tệp cũ và không tự ghi đè GoViet.gvbackup đã có sẵn nếu chưa xác nhận.

## Đo chuyển trang và rê chuột

Chạy riêng từng lệnh khi máy rảnh. Giữ nguyên mức DPI và chế độ nguồn giữa các lần đo.

```powershell
cargo test --release --locked -- bench_page_switches --ignored --test-threads=1 --nocapture
cargo test --release --locked -- bench_ui_actions --ignored --test-threads=1 --nocapture
cargo test --release --locked -- bench_artwork --ignored --test-threads=1 --nocapture
cargo test --release --locked -- draw_button_samples --test-threads=1 --nocapture
```

Bài đầu dùng cửa sổ Win32 ngoài màn hình, chuyển qua năm trang và hai mục cài đặt. Sau ba vòng làm nóng, mỗi thao tác có 30 mẫu, bao gồm xử lý lệnh và vẽ đồng bộ. Theo dõi trung vị, phân vị 95, bộ nhớ riêng đã cam kết của tiến trình kiểm thử và số đối tượng GDI. Bài thứ hai dùng 40 mẫu sau bốn lượt làm nóng để đo bấm lại tab, rê qua bảng và đổi chế độ. Bài này còn theo dõi 30 vòng ẩn và hiện cửa sổ. Hai bài cuối đo vẽ tranh và nút ở các mức chuyển màu. Các phép đo này không bao gồm thời gian màn hình hiển thị khung hình.

### Kết quả đo trước khi phát hành 2.1.2

So sánh hai bản dựng 2.1.2 trên cùng máy, trước và sau đợt tối ưu cuối. Mỗi giá trị là trung vị của ba lần chạy xen kẽ, lấy trung vị của từng lần chạy theo cách trên. Đơn vị là mili giây. Thời gian thực tế còn phụ thuộc cấu hình máy, DPI và tải hệ thống.

| Thao tác | Trước | Sau |
| --- | ---: | ---: |
| Bấm lại tab Gõ thử | 5,60 | 2,77 |
| Bấm lại tab Gõ tắt | 11,33 | 3,61 |
| Chuyển từ Gõ tắt sang Phím tắt | 11,47 | 8,01 |
| Mở Hướng dẫn từ Giao diện | 8,20 | 7,37 |
| Chuyển V/E | 4,23 | 1,37 |
| Đổi Telex/VNI | 2,11 | 0,38 |

Riêng thao tác rê chuột qua bảng Gõ tắt dao động giữa các lần chạy. Khi đo riêng `bench_ui_actions` thêm tám lần cho mỗi bản, trung vị là 1,13 ms trước và 1,11 ms sau. Chênh lệch này quá nhỏ để kết luận có cải thiện tốc độ rê chuột.

Trong cả ba lượt đo bản phát hành, số đối tượng GDI ở vòng thứ 30 là 24 khi ẩn và 25 khi hiện, bằng các giá trị ở vòng đầu. Đây là số đối tượng đồ họa trong tiến trình kiểm thử. Cần đo riêng mức dùng RAM của ứng dụng khi gõ hằng ngày.

Khi thử trực tiếp, rê nhanh qua các tab, đổi qua lại các mục Cài đặt, cuộn bảng Gõ tắt, nhập và xóa hết chữ ở Gõ thử. Kiểm tra chữ, nền, đường viền và chú thích trên cả nền sáng và tối. Đối chiếu RAM khi mở cửa sổ, sau khi đổi trang và sau khi thu xuống khay bằng cùng một cột trong Task Manager.

## Bộ nhớ khi duyệt thư mục

Ghi RAM riêng của tiến trình chính theo PID. Từ hộp thoại sao lưu, khôi phục hoặc nhập xuất TXT, bấm Duyệt, chuyển thư mục rồi hủy. Lặp lại với nhiều thư mục. Khi hộp chọn của Windows đang mở có thể có thêm một tiến trình GoViet.exe. Kiểm tra tiến trình tạm đã thoát sau khi chọn hoặc hủy, ô nhập còn hoạt động, thư mục và tên cũ được giữ khi hủy. Kiểm tra cả đường dẫn có dấu. Máy chặn tiến trình phụ vẫn có thể dùng hộp chọn trong ứng dụng.

Khi so sánh hai phiên bản, dùng cùng thiết lập, số hàng gõ tắt và trình tự mở tab. Đo riêng lúc vừa chạy trong khay, sau khi mở các tab, sau khi đóng hộp chọn tệp và sau khi ẩn lại. Dùng trung vị nhiều lượt và ghi rõ trạng thái ứng dụng. Phép đo lõi gõ không bao gồm thời gian của ứng dụng nhận chữ hoặc xử lý thông báo Windows.

## Khởi động và chuyển phiên

Kiểm tra cả tác vụ đang bật dùng --startup-portable và tác vụ cũ dùng --startup-tray. Khi đăng nhập, cả hai phải bật bộ gõ tiếng Việt trong khay. Tác vụ đã tắt phải giữ nguyên, kể cả khi còn mục Run cũ. Mở lại ứng dụng bình thường phải giữ lựa chọn tạm dừng. Cập nhật phải giữ trạng thái phiên, bản nháp và vùng chọn.

## Giới hạn

Ứng dụng chạy ở khay để xử lý phím. Khi thoát hẳn, ứng dụng dừng gõ. Cửa sổ đang chạy quyền quản trị có thể cần Gõ Việt cùng mức quyền. Tránh bật thêm bộ gõ khác cùng lúc.

Sau khi nhấp chuột hoặc di chuyển con trỏ, phím sửa có thể yêu cầu đọc vùng chữ gần con trỏ hoặc một phần dòng hiện tại qua Windows UI Automation và Win32. Phần này được xử lý cục bộ. Không dùng clipboard. Bỏ qua ô được nhận diện là mật khẩu. Ô không hỗ trợ, ô gợi ý trên thanh địa chỉ hoặc ứng dụng phản hồi quá chậm có thể cần chọn từ rồi gõ lại. Khi sửa từ cũ, thời hạn chờ là 16 ms cho phím có thể nối tiếp từ và 32 ms cho phím sửa trực tiếp. Ứng dụng bỏ qua phản hồi quá hạn hoặc khi tiêu điểm đã đổi. Đây là giới hạn chờ của thao tác này, không phải kết quả đo độ trễ gõ phím.

## Biên dịch và kiểm thử

Dùng Rust MSVC x64 và Windows SDK. Chạy từ thư mục gốc.

~~~powershell
cargo fmt --all -- --check
cargo test --workspace --locked -- --test-threads=1
cargo test --workspace --release --locked -- --test-threads=1
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo build --locked --release
cargo test --release --locked -p goviet -- bench_edit_guard bench_hosted_composition --ignored --test-threads=1 --nocapture
cargo run --locked --release -p telex --example bench
~~~

Tệp đầu ra là target/release/goviet.exe. Các bài thử mặc định dùng cửa sổ thử riêng và dữ liệu cấu hình tạm. Bài thử giao diện tạo ảnh BMP trong target. Bài thử đổi tên dùng điều khiển danh sách Windows thật. Everything dùng ô Edit với thanh công cụ mô phỏng. Bài thử gợi ý trình duyệt và Windows Search mô phỏng vùng chọn. Cần thử lại trong ứng dụng đích khi có thay đổi về cách nhận tiêu điểm hoặc xử lý phím.

Các bài thử bổ sung có đánh dấu ignore. Chỉ chạy từng bài khi có đủ điều kiện ghi trong mã. Bài release_handoff dùng GOVIET_TEST_PREVIOUS trỏ tới EXE bản trước. Bài validate_local_table và validate_local_backup chỉ đọc tệp từ GOVIET_TEST_TABLE và GOVIET_TEST_BACKUP. Bài published cần đúng bản đang phát hành trên GitHub.

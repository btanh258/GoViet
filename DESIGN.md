# Giao diện Gõ Việt Portable

[Xem cửa sổ, chủ đề và menu khay](docs/themes.md) · [Kiểm tra giao diện](TESTING.md)

## Cửa sổ chính

Cửa sổ dùng Segoe UI và bố cục 600 × 594 đơn vị ở 96 DPI. Khi chuyển màn hình, ứng dụng điều chỉnh tỉ lệ theo DPI và vùng làm việc khả dụng, giữ nguyên ô soạn và vùng chọn. Phần đầu có tranh theo mùa và một nút × để thu vào khay. Cửa sổ và menu có góc bo, bóng mềm và lớp làm mượt cho phép chuột đi qua. Khi rê chuột lên tên Gõ Việt, vùng sáng bám theo đường cong của góc menu.

Năm tab theo thứ tự **Gõ thử**, **Gõ tắt**, **Phím tắt**, **Cài đặt** và **Hướng dẫn**. Phím Tab đưa tiêu điểm qua các điều khiển. Cho biết vị trí tiêu điểm bằng màu nền. Giữ bản nháp khi chuyển tab hoặc thu vào khay bằng nút X.

- **Gõ thử** tách lựa chọn Telex/VNI khỏi lựa chọn Tiếng Việt/Tiếng Anh. Bảng tra phím đổi theo kiểu gõ. Tranh phủ kín ô trống, dịu xuống còn 65% bên dưới vùng chữ khi nhập và trở về toàn cảnh khi xóa hết. Hiệu ứng kéo dài 360 ms và chỉ chạy khi ô nhập chuyển giữa trống và có chữ. Nút sao chép báo thành công ngay trên nút.
- **Gõ tắt** có hai cột mã và nội dung thay thế, hiển thị tối đa 11 dòng cùng lúc. Ô tìm kiếm lọc cả hai cột. Dòng dưới con trỏ được tô nhẹ và hiện nút xóa. Hộp xác nhận hiển thị mã và nội dung, mặc định chọn Hủy. Thanh cuộn rộng 6 đơn vị khi nghỉ và 8 đơn vị khi tương tác.
- **Phím tắt** hiển thị hai cột thao tác, dùng màu nhấn khi chờ nhập tổ hợp. Hiển thị phím thực tế trong chú thích và hướng dẫn.
- **Cài đặt** gồm Giao diện, Nhập liệu, Hệ thống và Dữ liệu và phiên bản. Trong Gõ thử, nút Hỗ trợ gõ dùng chung biểu tượng bàn phím với Nhập liệu. Nút Hệ thống dùng chung biểu tượng máy tính với Hệ thống.
- **Hướng dẫn** có ô tìm kiếm và danh sách chủ đề ở bên trái. Phần bên phải giải thích cách thực hiện, ví dụ và cách hoàn tác khi có.

## Màu sắc và biểu tượng

Sáu chủ đề có hai bảng màu sáng và tối. Khi chọn Theo hệ thống, dùng chế độ màu của Windows. Khi chọn Theo mùa, dùng tháng địa phương để xác định chủ đề. Hai tùy chọn này độc lập với ngôn ngữ giao diện và chế độ gõ V/E. Ô chọn chủ đề dùng cùng biểu tượng với danh sách. Bốn cánh hồng, xanh lá, cam và xanh dương biểu thị chế độ Theo mùa. Ô Ngôn ngữ và danh sách chọn hiển thị quốc kỳ Việt Nam hoặc Vương quốc Anh cạnh tên ngôn ngữ. Cờ đổi theo ngôn ngữ giao diện, độc lập với chế độ gõ V/E.

Dùng màu của chủ đề đang hiển thị cho nền, chữ, đường phân cách, vùng chọn và biểu tượng. Các góc của ô nhập và hình minh họa dùng chung bán kính. Khung và tranh của ô Gõ thử được ghép trong bộ nhớ trước khi hiển thị. Chỉ sao chép phần tranh nằm dưới chữ vào ô nhập. Khi ô trống và hoạt ảnh đã dừng, giữ một bản tranh có sẵn đường viền. Khi chuyển trang hoặc ẩn cửa sổ, ứng dụng giải phóng bộ đệm tranh. Sau 10 giây thu xuống khay, Gõ Việt giải phóng các điều khiển của trang không dùng và tạo lại khi cần. Giữ nguyên ô Gõ thử, trang đang mở và ô tìm kiếm Hướng dẫn. Chỉ dọn bảng Gõ tắt nếu bảng đã lưu, không lọc và đang ở đầu danh sách.

Các nút chuyển màu trong 120 ms khi rê chuột vào và ra. Chỉ nút đang chuyển màu cần vẽ lại. Ghép nền, chữ và biểu tượng trong một bộ đệm nhỏ dùng chung rồi hiển thị một lần. Vùng nội dung lớn dùng bộ đệm tạm trong lần vẽ, không giữ lại cả cửa sổ. Dừng bộ hẹn giờ ở cuối hiệu ứng và đổi màu ngay khi người dùng tắt hoạt ảnh của Windows. Thanh cuộn của ô Gõ thử, bảng Gõ tắt và danh sách tệp trong ứng dụng dùng màu nhấn của chủ đề khi rê chuột, màu nhấn dịu hơn khi nghỉ và màu nhấn khi bấm trong lúc kéo.

Nút xóa mã gõ tắt, nút xác nhận xóa và nút Xóa thiết lập dùng màu nhấn của chủ đề. Mọi hàng công tắc đều đổi màu khi rê chuột. Mở rộng nền và vùng bấm thêm 8 đơn vị mỗi bên để giữ nguyên vị trí chữ và công tắc. Dấu × thu cửa sổ vẫn chuyển đỏ khi trỏ vào. Bóng cửa sổ và menu dùng màu đen trong suốt. Biểu tượng tệp EXE có màu cố định. Windows quản lý màu bôi đen văn bản, con trỏ nhập, phần chọn của danh sách tệp gốc và hộp chọn tệp hệ thống.

Căn giữa V và E trong cùng khung vuông bo góc. Hai nét ngang ngoài của E dài bằng nhau. Ở khay hệ thống, chỉ vẽ chữ V hoặc E trên nền màu theo chủ đề ở mọi kích thước. Trong cửa sổ và menu, họa tiết theo mùa có thể che một phần chữ. Chừa khoảng trống ở mép dưới và mép phải, dùng màu nền để tách họa tiết khỏi nét chữ. Menu khay và menu chuột phải trong ô nhập dùng cùng màu nền với cửa sổ, kể cả phần bo góc. Danh sách thả xuống trong Cài đặt dùng màu nền của ô chọn. Menu khay có chín mục chia thành bốn nhóm. Năm tùy chọn gõ xếp theo thứ tự trong Nhập liệu và hiện biểu tượng theo mùa ở bên phải khi bật. Dùng chuột hoặc phím mũi tên để chọn, Enter để thực hiện và Esc để đóng.

Kiểm tra hai ngôn ngữ giao diện, hai chế độ V/E, các mức DPI và nền sáng tối. Đặc biệt kiểm tra góc cửa sổ, vị trí biểu tượng và khả năng đọc nhãn khi đổi chủ đề.

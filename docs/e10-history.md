# tKey · Lịch sử kiểm thử đến E10 R8

[Bàn giao R8](e10-r8.md) · [Bàn giao R7](e10-r7.md) · [Bàn giao R6](e10-r6.md) · [Bàn giao R5](e10-r5.md) · [Bàn giao R4](e10-r4.md) · [Hướng dẫn kiểm tra R3](e10-r3.md) · [TSF và InputMethodKit](native-input.md)

Tài liệu này tóm lược kết quả qua các vòng thử để tái kiểm tra trên Windows và macOS. Mỗi kết quả chỉ áp dụng cho bản, cách phát phím và môi trường ghi trong mục đó. R3 dựa trên mốc phát hành 0.3.8 (`c6a77bb`). Các bản thử sau mốc này vẫn có thể hiển thị 0.3.8. Nhận diện bản bằng commit và đường dẫn tiến trình.

## Những tình huống cần giữ khi kiểm tra hồi quy

| Mốc | Phát hiện và mẫu cần kiểm tra lại |
|---|---|
| Phase 1–20, trước 0.3.8 | Telex kết hợp Tự khôi phục với chữ số có thể làm sai phần chữ bên trái. Thử giữ tiền tố `abc ` rồi gõ `user1 `, `wow3 `, xóa và gõ tiếp. Kiểm tra chuyển văn bản VIQR với “Bạn là ai?”, đường dẫn có dấu gạch chéo ngược và ký tự ngoài bảng TCVN3/VNI. Kiểm tra giới hạn từ gõ tắt theo chiều dài sau mã hóa, gồm 85 và 86 chữ ắ ở VIQR. |
| Phase 21–30 | Gõ dài, xóa, nhấp chuột, kéo chọn và di chuyển bằng bàn phím. Thông báo đổi ô có thể tới sau phím đầu. Phân biệt trạng thái trong lõi với nội dung và vùng chọn của ứng dụng. |
| 0.3.7 đến 0.3.8 | Kiểm tra khôi phục từ sau Backspace, gõ tắt bằng Space, Enter hoặc Shift riêng và đổi ứng dụng. Enter dùng để mở chat không được kích hoạt thay từ trước đó. Không thử với dữ liệu bí mật. |
| Phase 31–40, F2 | Khi Windows bận 35 ms sau khi chọn chữ a, bản F2 cho `vx` 20/20 lần. Không suy ra mọi lỗi mất dấu đều do khởi động lại hoặc hai hook cùng chạy. |
| C3 đến D5, Phase 41–50 | Sửa dấu tại con trỏ dùng vùng đệm 16 đơn vị UTF-16. Sau click, D5 đạt 48/48 ca phím đến ngay trên Windows so với 24/48 ở C3. Khi đổi giữa hai ô giống nhau, số lần sửa nhầm ở phép thử Windows giảm từ 40/40 xuống 0/40. |
| D5 đến E4, Phase 51–55 | Khi ứng dụng chen b giữa hai thao tác, trên ô ngắn Wine, D5 ra `vaã` 96/96 lần, E4 ra `vãb` 96/96. Thay vùng trực tiếp tránh được một số lỗi. Các ứng dụng chỉ nhận xóa và chèn riêng vẫn có rủi ro. |
| E7 đến E8f | Trên Wine với dòng dài, gõ `vabk`, Backspace hai lần rồi `x`. E7 giữ `vax` 48/48, E8 ra `vã` 48/48. Kiểm tra cả việc bỏ chọn khi đổi ô trong lúc sửa. E8f đã thử trong cửa sổ riêng, chưa đủ chứng cứ cho bộ gõ hệ thống ở mọi ứng dụng. |
| E9 | Bổ sung dịch vụ văn bản TSF trên Windows và InputMethodKit trên macOS dùng chung lõi. Cần phân biệt build, đăng ký, bật, chọn và thực sự xử lý phím. |
| E10 | Khay điều phối với nguồn nhập gốc để tránh xử lý một phím hai lần. Trên Edge Windows 10, gõ vật lý ra `vã` 5/5. Computer Use giữ chữ thô. Cần đối chứng cùng ô, cùng trạng thái nguồn nhập. |

## E10 R1 trên hai máy thật

- Windows 10 build 19045 gặp lỗi TSF `RegisterProfile` với HRESULT `0x80004005`. Hoàn tác trả 0. Chưa chứng minh nguyên nhân là thiếu quyền.
- macOS 15.7.7 đăng ký IMK thành công nhưng chưa bật hoặc chọn được nguồn nhập. ABC vẫn đang được chọn. Trong trình duyệt tích hợp, gõ tay `as ees vax chaof banj vieetj` từng cho `s s vx chf bj vij`. Khi chuyển sang tiếng Anh, `vax` được giữ nguyên.
- Mỗi máy có 20 lượt Computer Use giữ `vax`. Không dùng số này để đánh giá TSF hoặc IMK khi chưa chứng minh nguồn nhập đó đang xử lý phím.

## E10 R2

- Windows kiểm tra thêm hậu tố và trạng thái con trỏ, giữ cơ chế bỏ qua phím chèn. Với ô Edit trên Wine, 100/100 lượt có cờ LLKHF_INJECTED giữ `vax`, 100/100 lượt không cờ ra `vã`. Cờ này được đặt trong mô hình. Chưa đo nó trên sự kiện Computer Use thật.
- Trên Wine, bốn lượt đăng ký TSF trả `0x80004001`. Mã này khác R1 trên Windows. Không dùng nó làm bằng chứng R1 đã được sửa. Không tự nâng quyền để thử đăng ký toàn máy.
- macOS ưu tiên thay vùng văn bản qua AX ở ô phù hợp. Bản trung gian dùng sai chiều dài vùng cũ khi thay bằng kết quả dài hơn, ví dụ `oooc` thành `ôoc`. Tách hai độ dài đưa 216 sai khác Telex về 0 trên 36.888 mẫu Telex và VNI.
- Nếu ứng dụng tự đổi nội dung bên trong lần ghi cuối, mô hình AX vẫn từng ra `viã`. Tránh ghi lặp. Đây là ca riêng cần theo dõi cùng với `vaã`, `vx` và `vax`.
- Tại thời điểm bàn giao R3, chưa nhận được kết quả R2 từ hai phiên Desktop. Không mang số liệu máy thật của R1 sang R2.

## Vì sao có Game Mode

Telex đổi `w` thành `ư`. Simple Telex giữ `w` nhưng vẫn đổi `aw`, `as`, `dd`. Khi người dùng muốn điều khiển nhân vật, các chuyển đổi đó có thể lấy mất phím. Không có bằng chứng rằng game toàn màn hình luôn công bố ô chat cho hệ điều hành. R3 cho phép chọn cách nhận diện theo từng ứng dụng. Kiểm tra phím điều khiển và khả năng gõ vào chat độc lập.

## E10 R3 và R4

- [R3](e10-r3.md) tại `8b57082` là bản đối chứng. 90 vòng Wine có sẵn phân loại ô và 300 vòng Swift dùng dịch vụ giả lập. Chưa suy ra kết quả trong trận đấu. Khi mô phỏng AX báo thành công trước khi vùng chọn xuất hiện, R3 cho `as → s`, `ees → es`, `vax → vx`. Mất nhả Enter có thể khiến W tiếp tục được soạn sau khi đóng chat.
- [R4](e10-r4.md) bổ sung đối chiếu vùng chọn, xử lý phím giữ, phục hồi sau đổi ứng dụng và kiểm tra nguồn nhập. Trong mô hình, vùng chọn đến kịp cho `vã`, quá muộn có thể còn `va`. Trường hợp ứng dụng sửa chữ bên trong lần ghi cuối vẫn có thể ra `viã`. Ghi riêng tần suất từng kết quả.
- R4 không thay đổi kết luận về hai lỗi trên máy thật ở R1. Cần xác minh RegisterProfile trên Windows và chọn đúng IMK build 13 trên macOS. Đo trong ứng dụng thật trước khi kết luận về độ trễ, FPS và hiện tượng mất dấu.

## E10 R5

Mốc đối chứng là R4 tại `0efc087`. Khi mô phỏng Windows báo đã nhả một phím dấu mà hook vừa giữ, cả key và watchdog có thể làm mất trạng thái phím trong chat. Các phép thử chỉ gọi process trước đây không phủ nhánh này. Trên cả hai hệ, phím tiếp theo có thể thay chữ đang được tKey chọn nếu phản hồi tới trễ. Cũng đã mô phỏng được trường hợp AX ghi thành công nhưng báo lỗi và TSF chỉ tạo một phần hồ sơ.

[R5](e10-r5.md) bảo vệ các trường hợp trên, phân biệt phím điều khiển với phím đã bị giữ, thêm xác minh trước khi chuyển tiếp một ký tự chờ và bảo toàn thông tin khôi phục sau lỗi đăng ký. Vẫn phân biệt mất dấu, mất chữ và dư phím. Chưa có số liệu mới trên máy thật.

## E10 R6

Sau R5, PR #27 tăng hàng đợi từ một lên tám ký tự. PR #28 thay đổi cách xử lý phím do công cụ từ xa phát. PR #29–31 bổ sung chẩn đoán game, theo dõi hook và đồng bộ chat. PR #35 cập nhật xử lý AX và liên kết Windows. Xem thêm [hiện tượng trên 0.3.9](known-issues-0.3.9.md).

[R6](e10-r6.md) đối chiếu với 4001ecc. Giữ các ca n đến trước g khi vùng chọn đến trễ, phím thứ chín, mất riêng hook bàn phím khi chuột còn hoạt động, phản hồi chat từ cửa sổ cũ và UIA chậm sau Esc. Số liệu Wine và Swift giả lập trong bàn giao cần đối chứng trên hai máy thật.

## E10 R7

Sau [báo cáo Windows](e10-r6-windows-results.md) và [báo cáo macOS](e10-r6-macos-results.md), [R7](e10-r7.md) lấy 17c0328 làm đối chứng. Windows thay cửa sổ lấy mẫu cố định bằng theo dõi trong lúc hook im lặng và đọc lại khi con trỏ Edit lệch một đơn vị. macOS chuẩn bị ô trình duyệt, chờ con trỏ cập nhật, tách đường gửi dấu cho ô có gợi ý và tránh phát lại phím đang giữ. Cần đối chiếu ô đầu Firefox, Edge “Ga đi”, gõ chồng, độ trễ cực đại và chi phí xử lý toàn tiến trình trên máy thật.

## E10 R8

[Bàn giao R8](e10-r8.md) sử dụng [Windows R7](e10-r7-windows-results.md) và [macOS R7](e10-r7-macos-results.md) làm đối chứng. Windows nhận diện thanh địa chỉ qua UI Automation, giữ dự đoán con trỏ qua Space và kiểm tra sức khỏe bàn phím mỗi giây. macOS đọc đặc tính ô nhập, thử lại khi nhà cung cấp AX chưa sẵn sàng, không giữ phím của ô mới khi chưa ghi vào ô cũ. Thử danh sách gợi ý và tìm người sau @ trên cả ứng dụng quen thuộc và ứng dụng chưa có tên trong mã. Cần kiểm chứng trực tiếp trên hai máy.

## E10 R9

[Bàn giao R9](e10-r9.md) bổ sung đối chứng cho ba tình huống bị bỏ sót ở R8, gồm nhận nhầm ô địa chỉ, đổi ô khi biến đổi chữ và gợi ý mở lần đầu. Kiểm tra cả trường hợp chữ đổi nhưng vị trí con trỏ giữ nguyên. Mã đã qua thử trên Cloud. Cần kiểm tra ngắn trên máy gốc trước vòng thử diện rộng.

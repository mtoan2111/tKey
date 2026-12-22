# Nhận diện theo khả năng, không theo tên ứng dụng (macOS)

Trước đây tKey giữ nhiều danh sách mã ứng dụng: trình duyệt Chromium, trình duyệt nói chung, Teams, ChatGPT, Atlas, Spotlight. Mỗi ứng dụng mới gặp lỗi lại cần thêm một dòng. Mã trong `macos/` giờ không còn điều kiện nào theo tên. Khi gặp lỗi mới, hãy tìm **đặc điểm** mà ứng dụng công bố rồi sửa ở đó.

## Dấu hiệu đang dùng

| Câu hỏi | Dấu hiệu | Nơi đọc |
|---|---|---|
| Có chạy Chromium không (Chrome, Electron, CEF) | Có `Contents/Frameworks/*.framework/Resources/icudtl.dat`, tên framework là gì cũng được | `AppTraits` |
| Ô soạn thảo có nằm ở tiến trình con không (WebView2) | Có ứng dụng Chromium trong `Contents/Helpers` | `AppTraits` |
| Có phải trình duyệt không | `Info.plist` khai báo mở `http` và `https` | `AppTraits` |
| Bật cây trợ năng web bằng cách nào | Ưu tiên `AXManualAccessibility`. Chỉ dùng `AXEnhancedUserInterface` khi chắc chắn là Chromium và không có công tắc riêng | `WebAccessibility` |
| Ô này có phải nội dung web không | Có `AXStartTextMarker` (cả ba engine) | `EditorTraits` |
| Ô này do Chromium vẽ không | Có `ChromeAXNodeId` | `EditorTraits` |
| Bảng nổi nào đang giữ bàn phím (Spotlight, trình khởi chạy) | Cửa sổ nằm trên ứng dụng phía trước, `AXFrontmost` của ứng dụng đó là đúng, **và** nó chỉ ra được ô đang nhận phím (`AXFocusedUIElement`) | `KeyboardPanel` |
| Ô có tự điền phần còn lại không | Có vùng chọn kéo tới cuối ô, đứng ngay sau chữ tKey vừa gõ | `completed` |

## Quy tắc sửa chữ

1. **Gửi phím là mặc định** cho mọi nội dung web. Chỉ ô gốc của macOS dùng ghi Trợ năng, và chỉ cho phím dấu. Chromium nhận lệnh ghi rồi bỏ qua. Firefox 162.0.2 chèn chữ mà không thay vùng chọn (`haf` ra `hàa`), lặp lại được cả khi không chạy tKey.
2. **Danh sách gợi ý chiếm tiêu điểm không làm mất từ.** Khi gõ `@tên`, Trợ năng chỉ vào dòng gợi ý trong khi phím vẫn vào ô soạn. tKey giữ từ và chỉ xoá khi đọc thấy đúng những chữ vừa gõ trong ô đó.
3. **Không trả lời không có nghĩa là đã đổi ô.** Ứng dụng bận được chờ tối đa 0,3 giây mỗi phím. Sau hai phím liền không có trả lời, hoặc trong Game Mode, hạn quay về 45 ms. Chữ thường được cho qua và từ được giữ lại. Muốn xoá vẫn phải có trả lời.
4. **Phím bị dồn.** Hệ thống giao cả cụm phím dồn cho ứng dụng sau phím cuối, nên chờ chữ trước hiện ra là vô ích. tKey so ô với trạng thái trước cụm phím. Ngược lại, nếu phím không bị dồn mà ô vẫn hiện đúng từ của một đến ba phím trước, thì ô chỉ chậm (ví dụ chữ đầu vừa mở danh sách). tKey chờ tới gần hết hạn của phím. Ô hiện chữ khác thì vẫn từ chối nhanh như trước. Sau hai lần chờ vô ích trong 10 giây (ô từ chối chữ có dấu, ô giới hạn độ dài), tKey thôi chờ.
5. **Ô tìm kiếm nổi** có thể nuốt phím xoá khi đang nạp kết quả. tKey so ô với từ đã gõ và với các dạng thiếu phím xoá, ở phím kế tiếp hoặc sau 40, 110, 220 ms.
6. **Ứng dụng nền không trả lời** không bao giờ được chặn phím. Việc tìm bảng nổi chạy ở nền sau phím tắt hoặc cú bấm chuột.
7. **`AXFrontmost` một mình không chứng minh được gì.** Trung tâm thông báo và vài dịch vụ hệ thống luôn trả lời đúng, kể cả khi không có cửa sổ. Bản nháp đầu của thay đổi này chỉ hỏi `AXFrontmost`, nên mỗi khi có thông báo trên màn hình, mọi từ đều ra chữ thô tới khi thông báo biến mất. Các dịch vụ đó không chỉ ra được ô nào, còn Spotlight và trình khởi chạy thì có.
8. **Chữ mới không đi trên phím đang giữ.** Khi sửa dấu, tKey gửi chữ mới bằng một phím chữ cái giả. Nếu người dùng chưa nhả đúng phím đó, ứng dụng coi là phím lặp và bỏ chữ: `haf` ra `h`, `s]ar` ra `sa`. Trước đây tKey hỏi hệ thống phím nào đang giữ (`CGEventSource.keyState`). Trong ứng dụng đã cài, hệ thống trả lời là không giữ dù phím đang giữ (chưa rõ vì sao, cùng mã đó chạy từ Terminal thì trả lời đúng). Giờ tKey tự ghi phím nhấn và nhả từ chính các sự kiện nó nhận.
9. **Phím chỉ thêm chữ cũng dùng được khi danh sách gợi ý đang mở** (`]`, `[`, `w` đầu từ), với cùng điều kiện như mục 2: phải đọc thấy chữ vừa gõ trước con trỏ.
10. **Phím dấu gõ ngay sau khi đặt con trỏ** (`s`, `f`, `r`, `x`, `j`) được thử cho từ có sẵn trước. Nếu không có từ nào nhận dấu, hoặc con trỏ vừa sang ô khác, nó là chữ đầu của từ mới và được ghi nhớ như mọi chữ khác.
11. **Ô chữ ẩn trên một vùng vẽ.** PowerPoint không mô tả ô chữ trên trang chiếu, nhưng tiêu điểm vẫn cho biết phím đi đâu. Khi đang gõ chữ, hoặc đang chọn đúng một khung chữ hay bảng, nó báo khung cuộn (`AXScrollArea`) quanh vùng vẽ. Khi chọn ảnh, chọn nhiều hình, không chọn gì, xếp trang hoặc trình chiếu, nó báo vùng vẽ (`AXLayoutArea`) hoặc danh sách trang. Khung cuộn tự nó không dùng phím, nên tKey coi trường hợp đầu là ô chữ và sửa bằng phím. Các trường hợp sau luôn để phím đi thẳng, vì ở đó phím xoá sẽ xoá mất hình. Tiêu điểm được đọc lại ngay trước mỗi lần xoá.

Phần còn theo chữ là nhãn thanh địa chỉ (`address_label` trong `core/lib.rs`). Đó là nhãn giao diện, không phải tên ứng dụng, và dùng chung với Windows. Trên Windows chỉ còn một tên: `League of Legends.exe`, để gợi ý sẵn chế độ game khi người dùng thêm ứng dụng.

## Windows: gợi ý không phải là ô khác

Khi danh sách gợi ý mở, đổi dòng hoặc đóng, trình duyệt báo `EVENT_OBJECT_FOCUS` cho dòng đang sáng rồi cho chính ô soạn. Có ô phát sự kiện này sau từng chữ. Trước đây [input.rs](../windows/input.rs) bỏ từ đang gõ ở mọi sự kiện, nên `haf nooij` ở ô Ga đi của dsvn.vn ra `hà noọi` và `s]ar` ở ô địa chỉ Edge ra `sưả`.

Giờ sự kiện trong cùng cửa sổ chỉ yêu cầu nhận diện lại. [editor.rs](../windows/editor.rs) quyết định bàn phím còn ở ô cũ hay không:

1. Cùng phần tử UI Automation thì giữ từ.
2. Dòng danh sách, mục menu hoặc cây thì giữ từ và giữ loại của ô (địa chỉ, mật khẩu). Phần tử báo rằng chính nó không nhận được bàn phím (`IsKeyboardFocusable` sai) cũng vậy, dù thuộc loại nào: VS Code báo dòng gợi ý là một nhóm, còn ô soạn của Zalo cũng là nhóm nhưng nhận được bàn phím.
3. Trang vừa mở có thể trả lời thay cho ô. Nếu gợi ý xuất hiện trước khi thấy ô nào, ô đầu tiên thấy sau đó được coi là ô đang gõ.
4. Phần tử vừa bị xoá không trả lời thì hỏi lại, không coi là đã đổi ô.
5. Gõ lên một ô bảng tính đang chọn thì ứng dụng mở vùng soạn đã chứa sẵn chữ đầu. Vùng soạn đầu tiên hiện ra sau một dòng hay ô như vậy được coi là nơi đang gõ, dù nó thuộc loại nào.
6. Bấm chuột, Tab, Enter, Esc, đổi cửa sổ hoặc sang ô khác thì bỏ từ như trước.

Chữ đang gõ dở được chờ nhận diện tối đa 36 ms, và không vượt quá hạn 32 ms chung của mỗi phím. Trong Edge, từ sự kiện tới lúc nhận diện xong thường mất 4 ms, chậm nhất 9 ms. Excel cần khoảng 30 ms khi mở vùng soạn trên ô.

| Edge, phím giả, 60 ms mỗi phím | `6eaa24b` | Sau sửa |
|---|---:|---:|
| Ô mô phỏng Ga đi, 2 chuỗi | 0/4 | 4/4 |
| Ô có danh sách vẽ lại sau từng chữ, 2 chuỗi | 0/4 | 4/4 |
| `@Haf`, `@Nguyeexn Vawn`, `chaof @Haf` | 0/6 | 6/6 |
| Ô địa chỉ, `s]ar` và `haf nooij` | 1/4 | 4/4 |
| Ô tự điền, contenteditable, textarea | 12/12 | 12/12 |

Hai ô gợi ý được lặp thêm 32/32.

Lượt đo sau, trên bản có quy tắc 5. Phím giả 45 đến 70 ms mỗi phím, phím trước nhả sau khi phím sau đã nhấn 20 ms như gõ tay. Bật tuỳ chọn ô tự điền.

| Nơi gõ | Đúng |
|---|---:|
| Excel: bấm chuột vào ô trống rồi gõ `as`, `ddi`, `haf nooij` | 12/12 (trước đó `as` và `ddi` 0/8) |
| Excel: chọn ô bằng phím rồi gõ `haf nooij` | 28/28 |
| Word | 5/5 |
| Edge, Chrome, Firefox: 8 loại ô và ô địa chỉ | 19/19 mỗi trình duyệt |
| Telegram, mục Tin nhắn đã lưu | 12/12 |
| Zalo, My Documents | 12/12 |
| Teams, trò chuyện với chính mình, gồm `@Haf` và `chaof @Haf` | 16/16 |

Người dùng đã gõ tay đúng ở ô Ga đi của dsvn.vn và ô địa chỉ Edge với bản có quy tắc 1 đến 4.

### Phím mà tKey gửi đi

- **Phím xoá có mã vật lý (scan code) như phím thật.** Phần mềm điều khiển từ xa chuyển tiếp mã này. AnyDesk bỏ qua phím xoá không có mã, nên máy bên kia hiện `chao·ào` thay vì `chào`.
- **Ký tự tạm là một chữ cái (`ŋ`), không phải `·`.** PowerPoint coi `·` là dấu ngắt từ, viết hoa đầu câu, rồi dùng phím xoá kế tiếp để hoàn tác việc đó. Từ đầu câu vì vậy thừa một chữ: `haà`. macOS vẫn dùng `·`, nhưng không dùng ký tự tạm trong PowerPoint.

| Nơi gõ, 45 đến 70 ms mỗi phím | Trước | Sau |
|---|---:|---:|
| AnyDesk tới một máy Windows khác, ô địa chỉ Chrome, từ có dấu | 0/3 | 30/30 |
| VS Code, tệp văn bản | 7/12 | 24/24 |
| PowerPoint, từ đầu trong khung chữ | 0/16 | 8/8 |
| Notepad, Notepad++ | chưa đo | 12/12 mỗi ứng dụng |

Sau thay đổi này, Excel đạt 25/25, Word 5/5, Edge, Chrome, Firefox 19/19 mỗi trình duyệt, Telegram và Zalo 12/12 mỗi ứng dụng. Chưa đo lại Teams.

### Chương trình tự chiếm bàn phím

Remote Desktop ở chế độ toàn màn hình cài hook bàn phím riêng mỗi lần nhận bàn phím. Hook đó mới hơn hook của tKey nên Windows gọi nó trước, và nó không chuyển phím đi tiếp. tKey không thấy phím nào, máy bên kia nhận nguyên chữ đã gõ.

- **Nhận ra bằng dấu hiệu, không bằng tên.** Thời điểm nhập liệu cuối của Windows vẫn đổi khi phím bị lấy mất. Nếu trong một giây có nhập liệu, cửa sổ phía trước không đổi, mà hook bàn phím và hook chuột của tKey đều không được gọi, tKey cài lại hook. Hook cài sau đứng trước.
- **Nhớ chương trình đó.** Nếu sau khi cài lại, phím đến được tKey khi cửa sổ đó vẫn ở phía trước, tên tệp chạy được ghi vào `KeyboardTakers`. Từ đó, mỗi lần chương trình này nhận bàn phím, tKey đưa hook lên trước sau 120, 400 và 1000 ms, không chờ mất phím. Hook mới được cài trước khi gỡ hook cũ nên không phím nào lọt.

| Nơi gõ `tieengs vieetj` | Trước | Sau |
|---|---|---|
| Remote Desktop tới một máy Windows | `tieengs vieetj`, 2/2 lần (toàn màn hình, Notepad++) | người dùng gõ tay: có dấu |
| Cửa sổ thử lấy hết phím bằng hook riêng, lần đầu tKey gặp | sai 6/6 cụm | từ đầu sai, từ thứ hai trở đi đúng |
| Cùng cửa sổ, các lần chuyển sang sau đó, gõ sau 0,1 đến 1,5 giây | sai 6/6 | đúng 16/16 |

Với bản chẩn đoán cài lại hook mỗi giây, `việt` sang Notepad++ bên kia đúng dấu: Remote Desktop chuyển được phím xoá và ký tự Unicode của tKey.

Trong lượt gõ tay đó tKey chưa ghi tên Remote Desktop vào `KeyboardTakers`. Bản khi ấy chỉ ghi nếu phím tới trong hai giây sau khi cài lại hook; giới hạn này đã bỏ, và lần cài lại do bộ theo dõi Raw Input cũng được tính. Chưa đo lại trên Remote Desktop sau thay đổi này.

Giới hạn: lần đầu gặp một chương trình, một đến hai giây gõ đầu chưa có dấu. Dấu hiệu bị che nếu chuột di chuyển trong cùng giây đó. Với cửa sổ vừa mở, từ đầu tiên vẫn chưa có dấu (3/3 lần thử). Phần mềm máy ảo không chuyển được ký tự Unicode sang máy khách thì chưa thử.

**Còn lại trên Windows:**

- **Ô tự chọn sẵn phần gợi ý** (như thanh địa chỉ, nhưng trong trang web) vẫn cần bật tuỳ chọn **Ô tự điền gợi ý**. Khi tắt, `haf` ra `haà`. Edge khi tắt tuỳ chọn: 18/19, chỉ sai ca này.
- **Chưa thử**: gõ tay với quy tắc 5, nhóm chat có nhiều người, sửa giữa ô Excel có sẵn chữ (F2), Outlook, UltraViewer, TeamViewer.

Ứng dụng chạy quyền quản trị không nhận được tiếng Việt khi tKey chạy quyền thường, vì Windows không gọi hook của tiến trình quyền thấp hơn. Hãy bật **Chạy với quyền quản trị** trong mục Nâng cao.

## So với các dự án mã nguồn mở

Khảo sát bằng cách đọc mã ngày 2026-12-22, không chạy thử. Chỉ tham khảo ý tưởng, không chép mã.

| Dự án | Cách chọn đường sửa chữ |
|---|---|
| [OpenKey](https://github.com/tuyenvm/OpenKey) | Danh sách ngắn. Mặc định chèn một ký tự tạm ở mọi nơi |
| [Gõ Nhanh](https://github.com/khaphanspace/gonhanh.org) | Xét vai trò ô trước, rồi tới khoảng 36 trình duyệt và nhiều nhóm khác. Người dùng chỉnh được theo ứng dụng |
| [XKey](https://github.com/xmannv/xkey) | Khoảng 32 trình duyệt, 12 terminal. Luật theo mã, tiêu đề, vai trò và lớp DOM |
| [PHTV](https://github.com/PhamHungTien/PHTV) | Khoảng 85 mục trình duyệt. Tìm `AXWebArea` ở phần tử cha để tách thanh địa chỉ |
| [Caffee](https://github.com/khanhicetea/Caffee) | Theo dõi vùng chọn để nhận ra phần tự điền, vẫn kèm danh sách |
| [VKey](https://github.com/phatMT97/VKey) (Windows) | Lớp cửa sổ, và quét DLL WebView2 thay cho tên |
| [ibus-bamboo](https://github.com/BambooEngine/ibus-bamboo), [fcitx5-lotus](https://github.com/LotusInputMethod/fcitx5-lotus) | Người dùng tự chọn chế độ cho từng ứng dụng |

Trong số đã đọc, không bộ gõ tiếng Việt nào trên macOS bỏ hẳn được danh sách, và không dự án nào xử lý riêng danh sách gợi ý `@`. Ý đã áp dụng: gửi phím là mặc định, xét ô trước ứng dụng, nhận ra phần tự điền qua vùng chọn. Ý chưa áp dụng: bảng ghi đè theo ứng dụng do người dùng chỉnh, làm lối thoát khi một ứng dụng quá khác thường. Nhóm dễ cần tới nó là điều khiển máy từ xa, terminal và Excel.

## Kết quả đo (2026-12-22, macOS 15.7.7, Apple M1 Pro)

Gõ bằng phím giả có mã phím thật, bản dựng thử chạy riêng. "Cũ" là main 77f120f. Mã thử không đưa vào Git.

| Nơi gõ | Cũ | Mới |
|---|---|---|
| Chrome 159, 15 ca trên 8 ô | 10/15 | 15/15 |
| Firefox **162.0.2**, cùng bộ ca | 6/15 | 15/15 |
| WebKit (WKWebView), cùng bộ ca | chưa chạy đủ bộ | 15/15 |
| Teams, chat với chính mình, 9 ca | 2/9 (60 ms) | 9/9 (60 ms), 54/54 (25 ms, 6 lượt) |
| ChatGPT, 7 ca | 6/7 | 7/7 |
| Zalo, ô tìm kiếm, từ đầu tiên sau khi quay lại | 1/4 | 4/4 |
| Bảng nổi tự tạo, 10 lần mở | để nguyên `haf nooij` | 10/10 |
| Spotlight, `đường` | thỉnh thoảng sai | 12/12 |
| Độ trễ trong tKey ở Chrome, giữa / chậm nhất | 1,7–2,1 / 41–49 ms | 1,4 / 5–7 ms |

Độ trễ đo trước khi thêm quy tắc chờ ở mục 4. Quy tắc đó chỉ làm chậm phím khi ô chưa hiện chữ trước: chậm nhất 37 ms trong vòng lặp Teams và Zalo, khoảng 280 ms ở ô từ chối chữ có dấu.

Có thông báo trên màn hình: 7/7 ca với cửa sổ giả giống thông báo. Một thông báo thật cũng hiện ra giữa lượt gõ Teams, cả lượt đó vẫn đúng.

### Đo bằng phím ở tầng bàn phím

Phím giả gửi bằng `CGEvent` **không** làm lộ lỗi ở mục 8, vì vậy mọi bảng trên đều không thấy nó. Lần đo này gửi phím qua `IOHIDPostEvent`, giữ phím trước thêm 5 đến 90 ms sau khi nhấn phím sau, như khi gõ tay. "Cũ" là 6eaa24b với câu trả lời "không giữ" như trong ứng dụng đã cài.

| Nơi gõ | Cũ | Mới |
|---|---|---|
| Trang dsvn.vn thật, ô "Ga đi", `haf nooij` | `h nội` | `hà nội` |
| Chrome, ô thường và ô có gợi ý, `s]ar`, `haf nooij` | sai mọi lượt | đúng mọi lượt |
| Chrome, 6 loại ô, 60 ms mỗi phím | chưa đo | 18/18 |
| WebKit, 3 loại ô | `sa` | 9/9 |
| Firefox 162.0.2, 3 loại ô | `sa` | đúng mọi lượt |
| Từ đầu tiên sau khi chuyển ô, `s]ar`, `raf` (Chrome, Edge, WebKit, Firefox) | sai trong ô có gợi ý | đúng mọi lượt |
| Edge, trang dsvn.vn thật, ứng dụng đã cài, 8 ca, 70 đến 110 ms | chưa đo | 8/8 |
| Teams, chat với chính mình, `@` và ô tìm kiếm (18 ca tầng bàn phím, 7 ca phím giả) | `sa` | 25/25 |

Kiểm thử mới về sửa phím nên gửi phím ở tầng này.

## Còn lại

- **Firefox vừa mở** tự đứng khoảng 0,4 giây trong lúc gõ những từ đầu. Ở 100 ms mỗi phím, phần lớn phiên đúng hoàn toàn (có 1/6 phiên sai ở bản gần cuối). Ở 45 ms, một từ trong khoảng đó vẫn có thể mất dấu.
- **Ô tự điền trong Chrome ở 15 ms mỗi phím**: một lần ra `haf nội`, không lặp lại trong 16 ca sau. Người thật không gõ tới tốc độ này.
- **Unicode tổ hợp**: lùi con trỏ về từ `vang` rồi gõ `x` ra `vangx`. Bản cũ cũng vậy.
- **Trình khởi chạy vừa khởi động lần đầu** có thể lỡ một hai phím đầu, vì tKey chưa từng hỏi nó.
- **Hộp chữ vẽ trong Excel trên macOS** không nhận tiếng Việt. Excel không báo tiêu điểm nào ở đó, nên không phân biệt được chữ với hình. Ô bảng tính vẫn gõ đúng.
- **Chưa thử**: bản sửa mục 8 đến 10 bằng tay người và trong Zalo, Safari thật, Telegram, Raycast và Alfred thật, macOS 26, game.

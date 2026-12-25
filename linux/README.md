# tKey cho Linux (bản thử)

Gõ tiếng Việt qua IBus, không gạch chân chữ đang gõ. Dùng cho Ubuntu 20.04 trở lên, máy x64.

## Cài

```sh
sudo apt install ./tkey_*_amd64.deb
```

1. Đăng xuất rồi đăng nhập lại.
2. Mở **Settings → Keyboard → Input Sources**, bấm **+**, chọn **Vietnamese**, rồi chọn **Vietnamese (tKey)**. Nếu không thấy **Vietnamese** (thường gặp khi máy cài bằng tiếng Anh), chọn **Other** rồi kéo xuống gần cuối danh sách.
3. Chọn tKey ở biểu tượng bàn phím trên thanh trên cùng, hoặc nhấn <kbd>Super</kbd> + <kbd>Space</kbd>.

Trên KDE Plasma (Wayland): mở **System Settings → Keyboard → Virtual Keyboard**, chọn **IBus Wayland**, rồi chạy `ibus-setup` và thêm **Vietnamese - tKey** ở thẻ **Input Method**. Nếu bỏ qua bước Virtual Keyboard, Chrome không nhận bộ gõ.

Gỡ: bỏ tKey khỏi Input Sources, rồi chạy `sudo apt remove tkey`.

## Dùng

Biểu tượng **V** là đang gõ tiếng Việt, **E** là đang tắt. Bấm vào biểu tượng để:

- bật hoặc tắt tiếng Việt (hoặc nhấn <kbd>Ctrl</kbd> + <kbd>Shift</kbd> + <kbd>Space</kbd>);
- chọn **Telex** hoặc **VNI**;
- chọn đặt dấu kiểu mới (`hoà`) hay kiểu cũ (`hòa`);
- bật gõ tắt và mở danh sách gõ tắt.

Danh sách gõ tắt là tệp `~/.config/tkey/gotat.txt`. Mỗi dòng gồm mã, một phím Tab và nội dung, giống tệp xuất từ tKey trên Windows và macOS. Lưu tệp là dùng được ngay: gõ mã rồi nhấn phím cách. Gõ tắt chạy cả khi đang ở **E**.

Ô mật khẩu được để nguyên. Khi một chương trình trong terminal hỏi mật khẩu (`sudo`, `ssh`, `passwd`), tKey cũng ngừng bỏ dấu, ở mọi terminal, cho đến khi nhập xong. Nếu câu hỏi nằm trên máy khác, chẳng hạn chạy `sudo` sau khi đã `ssh` sang đó, tKey không biết được: hãy chuyển sang **E** trước.

Trên GNOME 50 (Ubuntu 26.04), GNOME không cho bộ gõ gửi phím Backspace; trên KDE Plasma (Wayland) tKey làm theo cùng cách. Vì vậy ở hai nơi này, trong vài chỗ không báo lại nội dung, như Google Docs hay terminal của VS Code, từ đang gõ có gạch chân cho đến khi gõ xong từ. Các ô nhập khác không có gạch chân.

## Nếu một ứng dụng gõ sai

tKey tự chọn cách xoá chữ cũ cho từng ứng dụng. Để thử cách khác cho mọi ứng dụng, đặt biến `TKEY_ERASE` là `backspace`, `terminal` hoặc `surrounding` trong `~/.config/environment.d/tkey.conf` rồi đăng nhập lại. Không dùng `surrounding` trên GNOME 46 và 47: ở đó nó có thể làm GNOME thoát đột ngột.

## Build

```sh
sudo apt install build-essential pkg-config libibus-1.0-dev
python3 scripts/linux.py        # build/linux
python3 scripts/linux.py deb    # dist/tkey_…_amd64.deb
```

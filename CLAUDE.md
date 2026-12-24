# Đệ Nhất Ngư Tông, bản APK (Rust + macroquad)

Đọc cuối `PORT_PLAN.md` trước khi sửa: mỗi bản có một mục ghi đã làm gì và điều cần nhớ.

## Kỹ năng làm game
Với mọi việc làm game (hình, giao diện, cảm giác bấm, tốc độ, âm thanh, nhịp kinh tế), mở kỹ năng `router` trong
`.claude/skills` trước rồi theo kỹ năng nó chỉ. Game dùng engine riêng (macroquad), nên đọc thêm
`.claude/skills/router/references/custom-engines.md`; phần mã mẫu của Godot, Unity, Roblox chỉ là ý tưởng.

Nguồn: github.com/gamedev-skills/awesome-gamedev-agent-skills, commit 2edd54a (21/12/2026), giấy phép Apache-2.0.
Chỉ chép 22 kỹ năng hợp với game này, bỏ các kỹ năng của engine khác. Muốn gỡ: xóa thư mục `.claude/skills`.

## Phát hành
1. Tăng `version`, `version_code`, `version_name` trong `Cargo.toml` và số bản của gói `game` trong `Cargo.lock`.
2. Viết ghi chú bản mới (một dòng) vào `ci/notes.txt`, chép y nguyên vào dòng đầu `ci/lich_su.txt` (số bản|tên|nội dung), thêm một mục vào `PORT_PLAN.md`.
3. `cargo test --release`, rồi push lên `main`. GitHub Actions tự dựng APK và đăng lên nhánh `update`; game tự báo có bản mới.

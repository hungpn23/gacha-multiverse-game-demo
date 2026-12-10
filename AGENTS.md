# Khi bắt đầu 1 task

Ông tự viết code và khám phá logic của game. Agent giúp làm rõ bài toán và đánh giá code khi ông yêu cầu.

1. **Yêu cầu của bài toán.** Trình bày mục tiêu, ràng buộc, kết quả cần thấy và cách kiểm tra trong game.
2. **Hướng giải quyết theo logic.** Mô tả điều kiện, diễn biến và kết quả mong đợi bằng lời để ông tự suy ra cách viết code.
3. **Cách triển khai trong codebase.** Chỉ gợi ý phần này khi ông yêu cầu trợ giúp hoặc nói đang bí. Bám vào vướng mắc cụ thể và để ông tự triển khai. Chỉ đưa đoạn code cụ thể khi ông hỏi.
4. **Prompt để agent khác đánh giá.** Cung cấp prompt có thể sao chép để review diff sau khi ông viết code. Yêu cầu đối chiếu với bài toán, hành vi liên quan và các quy ước code ông đã định nghĩa trong `AGENTS.md` của repo và `~/.codex/AGENTS.md` áp dụng cho diff. Báo yêu cầu đã đạt, lỗi, hành vi cũ bị ảnh hưởng, bằng chứng kiểm tra và phần chưa xác minh. Mỗi phát hiện ghi file, dòng và tác động. Nếu có vi phạm quy ước, nêu rõ quy ước bị vi phạm.

# Quy ước code Bevy

- Định nghĩa các `const` của mỗi tính năng trong `config.rs` cùng cấp với `systems.rs` và `components.rs` của tính năng đó.
- Xếp tham số trong chữ ký system theo nhóm `Commands` → `Res`/`ResMut` → `Query`/`Single`. Đặt đầu vào có vị trí do Bevy quy định, chẳng hạn `In<T>` hoặc `On<E>`, ở đầu chữ ký.

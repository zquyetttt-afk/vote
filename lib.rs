#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Symbol};

// Định nghĩa các key để lưu trữ dữ liệu trong Storage
const VOTE_COUNT: Symbol = symbol_short!("VOTES");
const HAS_VOTED: Symbol = symbol_short!("VOTED");

#[contract]
pub struct VotingContract;

#[contractimpl]
impl VotingContract {
    /// Hàm bỏ phiếu: true là đồng ý, false là phản đối
    pub fn vote(env: Env, voter: Address, approve: bool) {
        // 1. Xác thực định danh người bỏ phiếu
        voter.require_auth();

        // 2. Kiểm tra xem người này đã bỏ phiếu chưa (Tránh spam)
        if env.storage().persistent().has(&(HAS_VOTED, voter.clone())) {
            panic!("Ban da bo phieu roi!");
        }

        // 3. Lấy số phiếu hiện tại hoặc khởi tạo bằng 0
        let mut current_votes: i32 = env.storage().persistent().get(&VOTE_COUNT).unwrap_or(0);

        // 4. Cập nhật kết quả (tăng 1 nếu true, giảm 1 nếu false)
        if approve {
            current_votes += 1;
        } else {
            current_votes -= 1;
        }

        // 5. Lưu kết quả và đánh dấu người dùng đã bỏ phiếu
        env.storage().persistent().set(&VOTE_COUNT, &current_votes);
        env.storage().persistent().set(&(HAS_VOTED, voter), &true);
    }

    /// Hàm xem kết quả hiện tại
    pub fn get_score(env: Env) -> i32 {
        env.storage().persistent().get(&VOTE_COUNT).unwrap_or(0)
    }
}
#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, vec, Env, Symbol, Vec};

// Định nghĩa struct cho Contract của bạn
#[contract]
pub struct HelloContract;

// Triển khai các hàm cho Contract
#[contractimpl]
impl HelloContract {
    /// Hàm `hello` nhận vào một tham số `to` (kiểu Symbol) 
    /// và trả về một mảng (Vec) chứa chữ "Hello" và giá trị `to`.
    pub fn hello(env: Env, to: Symbol) -> Vec<Symbol> {
        vec![&env, symbol_short!("Hello"), to]
    }
}

// (Tùy chọn) Thêm unit test ngay trong file lib.rs
#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::Env;

    #[test]
    fn test_hello() {
        let env = Env::default();
        let contract_id = env.register_contract(None, HelloContract);
        let client = HelloContractClient::new(&env, &contract_id);

        let words = client.hello(&symbol_short!("Dev"));
        
        assert_eq!(
            words,
            vec![&env, symbol_short!("Hello"), symbol_short!("Dev"),]
        );
    }
}
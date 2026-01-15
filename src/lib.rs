#![allow(unexpected_cfgs)]

use solana_program::sysvar::Sysvar;
// 定义入口函数
solana_program::entrypoint!(process_instruction);



pub fn process_instruction_mint(
    program_id: &solana_program::pubkey::Pubkey,
    accounts: &[solana_program::account_info::AccountInfo],
    data: &[u8],
) -> solana_program::entrypoint::ProgramResult {

    let accounts_iter = &mut accounts.iter();let accounts_iter = &mut accounts.iter();
    let account_user = solana_program::account_info::next_account_info(accounts_iter)?;
    let account_user_pda = solana_program::account_info::next_account_info(accounts_iter)?;
    let _ = solana_program::account_info::next_account_info(accounts_iter)?; // Program system
    let _ = solana_program::account_info::next_account_info(accounts_iter)?; // Program sysvar rent
    

    // Only Ada can mint more Thai Baht. 只允许Ada铸造更多的泰铢
    // assert_eq!(*account_user.key, solana_program::pubkey!("6ASf5EcmmEHTgDJ4X4ZT5vT6iHVJBXPg5AN5YoTCpGWt"));

    // not initialized account -> help initialize it
    if **account_user.try_borrow_lamports().unwrap() == 0 {
        // 拿到最少的rent exemption, u64 size is 8
        let rent_exemption = solana_program::rent::Rent::get()?.minimum_balance(8);
        // bump seed
        let bump_seed = solana_program::pubkey::Pubkey::find_program_address(&[&account_user.key.to_bytes()], program_id).1;
        // 创建账户 (invoked_signed 需要签名账户)
        solana_program::program::invoke_signed(
            &solana_program::system_instruction::create_account(
                account_user.key,
                account_user_pda.key,
                rent_exemption,
                8,
                program_id,
            ),
            accounts,
            &[&[&account_user.key.to_bytes(), &[bump_seed]]],
        )?;
        // 向用户对应的PDA账户写入数据
        account_user_pda.data.borrow_mut().copy_from_slice(&u64::MIN.to_be_bytes());
    }
    //Mint 逻辑
    //准备一个 8 字节缓冲区
    let mut buf = [0u8; 8];

    //从 PDA 账户数据读取旧值(old) borrow() 取出账户 data 的不可变借用
    buf.copy_from_slice(&account_user_pda.data.borrow());
    let old = u64::from_be_bytes(buf);

    //从指令输入 data 读取增量(inc), 要求 data.len() == 8, 把它按大端序解释为 u64 得到 inc。
    buf.copy_from_slice(&data);
    let inc = u64::from_be_bytes(buf);

    //做安全加法并得到新值(new)
    let new = old.checked_add(inc).unwrap();

    //把新值写回 PDA 账户数据
    account_user_pda.data.borrow_mut().copy_from_slice(&new.to_be_bytes());

    
    Ok(())
}

pub fn process_instruction_transfer(
    program_id: &solana_program::pubkey::Pubkey,
    accounts: &[solana_program::account_info::AccountInfo],
    data: &[u8],
) -> solana_program::entrypoint::ProgramResult {

    let accounts_iter = &mut accounts.iter();
    let account_user = solana_program::account_info::next_account_info(accounts_iter)?;
    let account_user_pda = solana_program::account_info::next_account_info(accounts_iter)?;
    let account_into = solana_program::account_info::next_account_info(accounts_iter)?;
    let account_into_pda = solana_program::account_info::next_account_info(accounts_iter)?;
    let _ = solana_program::account_info::next_account_info(accounts_iter)?; // Program system
    let _ = solana_program::account_info::next_account_info(accounts_iter)?; // Program sysvar rent

    //recipient account is not initialized. Create an account and write data into it.
    if **account_into.try_borrow_lamports().unwrap() == 0 {
        let rent_exemption = solana_program::rent::Rent::get()?.minimum_balance(8);
        let bump_seed = solana_program::pubkey::Pubkey::find_program_address(&[&account_into.key.to_bytes()], program_id).1;
        solana_program::program::invoke_signed(
            &solana_program::system_instruction::create_account(
                account_into.key,
                account_into_pda.key,
                rent_exemption,
                8,
                program_id,
            ),
            accounts,
            &[&[&account_into.key.to_bytes(), &[bump_seed]]],
        )?;
        account_into_pda.data.borrow_mut().copy_from_slice(&u64::MIN.to_be_bytes());
    }

    //转账操作时必须验证发送人的 pda 账户确实属于发送人, 防止攻击者伪造发送人账户进行转账
    let account_need_pda = solana_program::pubkey::Pubkey::find_program_address(&[&account_user.key.to_bytes()], program_id).0;
    assert_eq!(account_user_pda.key, &account_need_pda);

    //Transfer 逻辑
    let mut buf = [0u8; 8];
    //从发送人的 PDA 账户数据读取旧值(old_user)
    buf.copy_from_slice(&account_user_pda.data.borrow());
    let old_user = u64::from_be_bytes(buf);
    //从接收人的 PDA 账户数据读取旧值(old_into)
    buf.copy_from_slice(&account_into_pda.data.borrow());
    let old_into = u64::from_be_bytes(buf);

    //从指令输入 data 读取增量(inc), 要求 data.len() == 8, 把它按大端序解释为 u64 得到 inc。
    buf.copy_from_slice(&data);
    let inc = u64::from_be_bytes(buf);

    //做安全减法并得到新值(new_user)
    let new_user = old_user.checked_sub(inc).unwrap();
    //做安全加法并得到新值(new_into)
    let new_into = old_into.checked_add(inc).unwrap();

    //把新值写回发送人的 PDA 账户数据
    account_user_pda.data.borrow_mut().copy_from_slice(&new_user.to_be_bytes());
    //把新值写回接收人的 PDA 账户数据
    account_into_pda.data.borrow_mut().copy_from_slice(&new_into.to_be_bytes());

    Ok(())
}

pub fn process_instruction(
    program_id: &solana_program::pubkey::Pubkey,
    accounts: &[solana_program::account_info::AccountInfo],
    data: &[u8],
) -> solana_program::entrypoint::ProgramResult {
    assert!(data.len() >= 1);
    match data[0] {
        // 当第一个字节是 0x00, 就执行铸造操作
        0x00 => process_instruction_mint(program_id, accounts, data),
        // 当第一个字节是 0x01, 就执行两个账户之间的转账操作
        0x01 => process_instruction_transfer(program_id, accounts, data),
        _ => unreachable!(),
    }
}
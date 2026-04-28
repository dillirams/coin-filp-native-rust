use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{AccountInfo, next_account_info},
     entrypoint::{ ProgramResult}, 
     msg, 
     native_token::LAMPORTS_PER_SOL, 
     program::{invoke,invoke_signed}, 
     program_error::ProgramError,
      pubkey::Pubkey, 
      system_instruction, 
      sysvar::{Sysvar, rent::Rent, clock::Clock},
      system_program,
      entrypoint
};

entrypoint!(process_instruction);

#[derive(BorshDeserialize,BorshSerialize)]
enum ProgramInsruction{
    PlayGame{
        amount:u64,
        coin:u8
    }
}

pub fn process_instruction(
    program_id:&Pubkey,
    accounts:&[AccountInfo],
    instruction_data:&[u8]
)->ProgramResult{

    let mut iter=accounts.iter();
    let house_account=next_account_info(&mut  iter)?;
    let pda_account=next_account_info(&mut iter)?;
    let user_account=next_account_info(&mut iter)?;
    let system_program_account=next_account_info(&mut iter)?;

    let program_instruction=ProgramInsruction::try_from_slice(instruction_data)?;

     if !house_account.is_signer || !user_account.is_signer {
        msg!("House and User must both sign");
        return Err(ProgramError::MissingRequiredSignature);
    }

    if *system_program_account.key != system_program::id() {
        msg!("Invalid system program");
        return Err(ProgramError::IncorrectProgramId);
    }

    let seeds=&[b"pda",user_account.key.as_ref()];
   let (expected_pda, bump_seed)= Pubkey::find_program_address(seeds, program_id);

   let signer_seeds: &[&[&[u8]]] = &[&[b"pda", user_account.key.as_ref(), &[bump_seed]]];


     if(expected_pda!=*pda_account.key){
    msg!("Invalid pda passed");
    return Err(ProgramError::IncorrectProgramId);
   }

   if pda_account.lamports()==0{
    let rent=Rent::get()?;
    let space:usize=8;
    let lamports_required=rent.minimum_balance(space);

    let create_pda_ix=system_instruction::create_account(
        user_account.key,
        pda_account.key, 
        lamports_required, 
        space as u64, 
        program_id
    );
    invoke(&create_pda_ix,
    &[user_account.clone(),pda_account.clone(), system_program_account.clone()])?;
   }

       match program_instruction {
           ProgramInsruction::PlayGame { amount,coin }=>{
            if(amount<=0 || coin>1){
                msg!("Invalid amount and coin choice");
                return Err(ProgramError::InvalidInstructionData);
            }
            msg!("sol transfer from house and user");
            let user_transfer_ix=system_instruction::transfer(
                user_account.key, 
                pda_account.key, 
                amount
            );
            invoke(&user_transfer_ix, &[
                user_account.clone(),
                pda_account.clone(),
                system_program_account.clone()
            ],
        )?;

         let house_transfer_ix=system_instruction::transfer(
                house_account.key, 
                pda_account.key, 
                amount
            );

            invoke(&house_transfer_ix, &[
                house_account.clone(),
                pda_account.clone(),
                system_program_account.clone()
            ])?;

             let clock=Clock::get()?;
            let current_slot=clock.slot;

            let  coin_flip=if current_slot % 2 ==0{
                0
            }else {
                1
            };
            if(coin==coin_flip){
                msg!("user won");
              let pda_user_ix=  system_instruction::transfer(
                pda_account.key,
                 user_account.key, 
                 2*amount
                );

                invoke_signed(
                    &pda_user_ix,
                     &[
                        pda_account.clone(),
                        user_account.clone(),
                        system_program_account.clone()
                     ], 
                     signer_seeds
                    )?;



              
            }else {
                
                msg!("house won");
              let pda_user_ix=  system_instruction::transfer(
                pda_account.key,
                 house_account.key, 
                 2*amount
                );

                invoke_signed(
                    &pda_user_ix,
                     &[
                        pda_account.clone(),
                        house_account.clone(),
                        system_program_account.clone()
                     ], 
                     signer_seeds
                    )?;
            }
           }

       }
   

 

    Ok(())
}
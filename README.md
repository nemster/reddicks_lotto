# Reddicks lotto

This blueprint allows users to deposit a fixed amount of some coins and eventually receive a percentage of the jackpot for this.  
The jackpot is composed of all of the coins the users deposited plus any coin the owner adds (the owner can deposit any coin).  
At each user deposit a `UserPlayed` event is emitted; when this happens an external script generates a random number from 0 to 1,000,000 and passes it to the component.  
The owner can define a threshold for the winning random number and the percentage of the jackpot that goes to the winner.  

## `new`
Use this function to instatiate a new ReddicksLotto component and set configuration values.  

```
CALL_FUNCTION
    Address("<PACKAGE_ADDRESS>")
    "ReddicksLotto"
    "new"
    Address("<OWNER_BADGE_ADDRESS>")
    Address("<BOT_BADGE_ADDRESS>")
    Map<Address, Decimal>(
        Address("<ACCEPTED_COIN_ADDRESS>") => Decimal("<ACCEPTED_AMOUNT>"),
        ...
    )
    <PRIZE_PERCENTAGE>u8
    <WINNING_THRESHOLD>u32
;
```

`<PACKAGE_ADDRESS>`: the address of the package containing the `ReddicksLotto` blueprint.  
`<OWNER_BADGE_ADDRESS>`: resource address of the owner badge.  
`<BOT_BADGE_ADDRESS>`: resource address of the badge owned by the script generating random numbers.  
`<ACCEPTED_COIN_ADDRESS>`: resource address of one of the coins that the component will accept from users.  
`<ACCEPTED_AMOUNT>`: the amount of coins that the user can deposit.  
`<PRIZE_PERCENTAGE>`: an integer number representing the percentage of the jackpot that goes to a winner.  
`<WINNING_THRESHOLD>`: the threshold to decide if a random number is a winner or a loser.  

## `update_settings`
The owner can invoke this method to change the component settings.  

```
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "create_proof_of_amount"
    Address("<OWNER_BADGE_ADDRESS>")
    Decimal("1")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "update_settings"
    Map<Address, Decimal>(
        Address("<ACCEPTED_COIN_ADDRESS>") => Decimal("<ACCEPTED_AMOUNT>"),
        ...
    )
    <PRIZE_PERCENTAGE>u8
    <WINNING_THRESHOLD>u32
;
``` 

`<ACCOUNT_ADDRESS>`: the account address containing the owner badge.  
`<OWNER_BADGE_ADDRESS>`: resource address of the owner badge.  
`<COMPONENT_ADDRESS>`: the address of the `ReddicksLotto` component created by the `new` function.  
`<ACCEPTED_COIN_ADDRESS>`: resource address of one of the coins that the component will accept from users.  
`<ACCEPTED_AMOUNT>`: the amount of coins that the user can deposit.  
`<PRIZE_PERCENTAGE>`: an integer number representing the percentage of the jackpot that goes to a winner.  
`<WINNING_THRESHOLD>`: the threshold to decide if a random number is a winner or a loser.  

## `deposit_prize`
The owner can invoke this method to add any coin to the jackpot (even if deposits of this coin are not allowed for the users).  

```
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "create_proof_of_amount"
    Address("<OWNER_BADGE_ADDRESS>")
    Decimal("1")
;
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "withdraw"
    Address("<COIN_ADDRESS">)
    Decimal("<COIN_AMOUNT>")
;
TAKE_ALL_FROM_WORKTOP
    Address("<COIN_ADDRESS">)
    Bucket("prize")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "deposit_prize"
    Bucket("prize")
; 
```

`<ACCOUNT_ADDRESS>`: the account address containing the owner badge.  
`<OWNER_BADGE_ADDRESS>`: resource address of the owner badge.  
`<COIN_ADDRESS>`: the resource address of the coins to deposit.  
`<COIN_AMOUNT>`: the amount of coins to deposit.  
`<COMPONENT_ADDRESS>`: the address of the `ReddicksLotto` component created by the `new` function.  

## `withdraw_prize`
The owner can call this method do withdraw any coin from the jackpot.  

```
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "create_proof_of_amount"
    Address("<OWNER_BADGE_ADDRESS>")
    Decimal("1")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "withdraw_prize"
    Address("<COIN_ADDRESS">)
    Some(Decimal("<COIN_AMOUNT>"))
;
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "deposit_batch"
    Expression("ENTIRE_WORKTOP")
;
```

`<ACCOUNT_ADDRESS>`: the account address containing the owner badge.  
`<OWNER_BADGE_ADDRESS>`: resource address of the owner badge.  
`<COIN_ADDRESS>`: the resource address of the coins to withdraw.  
`<COIN_AMOUNT>`: the amount of coins to withdraw. Replace `Some(Decimal("<COIN_AMOUNT>"))` with `None` to withdraw the whole available amount.  
`<COMPONENT_ADDRESS>`: the address of the `ReddicksLotto` component created by the `new` function.  

## `play`
Users have can use this method to deposit one of the acceptable coins.  

```
CALL_METHOD
    Address("<ACCOUNT_ADDRESS>")
    "withdraw"
    Address("<COIN_ADDRESS">)
    Decimal("<COIN_AMOUNT>")
;
TAKE_ALL_FROM_WORKTOP
    Address("<COIN_ADDRESS">)
    Bucket("deposit")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "play"
    Address("<ACCOUNT_ADDRESS>")
    Bucket("deposit")
;
```

`<ACCOUNT_ADDRESS>`: the user account address.  
`<COIN_ADDRESS>`: the resource address of the coins to deposit.  
`<COIN_AMOUNT>`: the amount of coins to deposit.  
`<COMPONENT_ADDRESS>`: the address of the `ReddicksLotto` component created by the `new` function.  

## `win`
The bot invokes this method at each deposit to input the random number in the component.  

```
CALL_METHOD
    Address("<BOT_ACCOUNT_ADDRESS>")
    "create_proof_of_amount"
    Address("<BOT_BADGE_ADDRESS>")
    Decimal("1")
;
CALL_METHOD
    Address("<COMPONENT_ADDRESS>")
    "win"
    Address("<ACCOUNT_ADDRESS>")
    <RANDOM_NUMBER>u32
;
```
`<BOT_ACCOUNT_ADDRESS>`: the account address owning the bot badge.  
`<BOT_BADGE_ADDRESS>`: resource address of the bot badge.  
`<COMPONENT_ADDRESS>`: the address of the `ReddicksLotto` component created by the `new` function.  
`<ACCOUNT_ADDRESS>`: the user account address (taken from the `UserPlayed` event).  
`<RANDOM_NUMBER>`: a random number form 0 to 1,000,000 that will be compared with the winning threshold.  


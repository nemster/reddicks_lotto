use scrypto::prelude::*;

#[derive(ScryptoSbor, ScryptoEvent)]
struct UserPlayed {
    account: Global<Account>,
}

#[blueprint]
#[events(UserPlayed)]
mod reddicks_lotto {

    enable_method_auth! {
        roles {
            bot => updatable_by: [OWNER];
        },
        methods {
            update_settings => restrict_to: [OWNER];
            deposit_prize => restrict_to: [OWNER];
            withdraw_prize => restrict_to: [OWNER];
            play => PUBLIC;
            win => restrict_to: [bot];
        }
    }

    struct ReddicksLotto {
        accepted_coins: IndexMap<ResourceAddress, Decimal>,
        prizes: IndexMap<ResourceAddress, Vault>,
        prize_percentage: u8,
        winning_threshold: u32,
    }

    impl ReddicksLotto {

        pub fn new(
            owner_badge_address: ResourceAddress,
            bot_badge_address: ResourceAddress,
            accepted_coins: IndexMap<ResourceAddress, Decimal>,
            prize_percentage: u8,
            winning_threshold: u32,
        ) -> Global<ReddicksLotto> {
            assert!(
                prize_percentage <= 100,
                "Invalid prize_percentage"
            );

            let mut prizes = IndexMap::new();
            for coin in accepted_coins.keys() {
                prizes.insert(
                    *coin,
                    Vault::new(*coin),
                );
            }

            Self {
                accepted_coins: accepted_coins,
                prizes: prizes,
                prize_percentage: prize_percentage,
                winning_threshold: winning_threshold,
            }
            .instantiate()
            .prepare_to_globalize(OwnerRole::Updatable(rule!(require(owner_badge_address))))
            .roles(roles!(
                bot => rule!(require(bot_badge_address));
            ))
            .globalize()
        }

        pub fn update_settings(
            &mut self,
            accepted_coins: IndexMap<ResourceAddress, Decimal>,
            prize_percentage: u8,
            winning_threshold: u32,
        ) {
            assert!(
                prize_percentage <= 100,
                "Invalid prize_percentage"
            );

            for coin in accepted_coins.keys() {
                if self.prizes.get(coin).is_none() {
                    self.prizes.insert(
                        *coin,
                        Vault::new(*coin),
                    );
                }
            }

            self.accepted_coins = accepted_coins;
            self.prize_percentage = prize_percentage;
            self.winning_threshold = winning_threshold;
        }

        pub fn deposit_prize(
            &mut self,
            prize_bucket: Bucket,
        ) {
            let prize_address = prize_bucket.resource_address();

            let opt_vault = self.prizes.get_mut(&prize_address);
            match opt_vault {
                None => {
                    drop(opt_vault);
                    self.prizes.insert(
                        prize_address,
                        Vault::with_bucket(prize_bucket),
                    );
                },
                Some(vault) => vault.put(prize_bucket),
            }
        }

        pub fn withdraw_prize(
            &mut self,
            prize_address: ResourceAddress,
            amount: Option<Decimal>,
        ) -> Bucket {
            let vault = self.prizes.get_mut(&prize_address).unwrap();

            match amount {
                None => vault.take_all(),
                Some(amount) => vault.take(amount),
            }
        }

        pub fn play(
            &mut self,
            account: Global<Account>,
            coin_bucket: Bucket,
        ) {
            let coin_address = coin_bucket.resource_address();

            let expected_amount = self.accepted_coins.get(&coin_address).expect("Wrong coin");
            assert!(
                coin_bucket.amount() >= *expected_amount,
                "Not enough coins"
            );

            self.prizes.get_mut(&coin_address).unwrap().put(coin_bucket);

            Runtime::emit_event(
                UserPlayed {
                    account: account,
                }
            );
        }

        pub fn win(
            &mut self,
            mut account: Global<Account>,
            chance: u32,
        ) {
            if chance < self.winning_threshold {
                return;
            }

            let mut buckets: Vec<Bucket> = vec![];
            for vault in self.prizes.values_mut() {
                let vault_amount = vault.amount();
                if vault_amount > Decimal::ZERO {
                    buckets.push(
                        vault.take_advanced(
                            self.prize_percentage * vault_amount,
                            WithdrawStrategy::Rounded(RoundingMode::ToZero)
                        )
                    );
                }
            }

            account.try_deposit_batch_or_abort(
                buckets,
                None
            );
        }
    }
}

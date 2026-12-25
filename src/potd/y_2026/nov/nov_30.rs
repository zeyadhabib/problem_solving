struct Cashier {
    n: i32,
    ctr: i32,
    discount_factor: f64,
    price_by_id: [Option<i32>; 201],
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Cashier {
    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut price_by_id = [None; 201];
        for (id, price) in products.into_iter().zip(prices) {
            price_by_id[id as usize] = Some(price);
        }
        Self {
            n,
            ctr: 0,
            discount_factor: f64::from(100 - discount) / 100.0,
            price_by_id,
        }
    }

    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let bill = product
            .into_iter()
            .zip(amount)
            .map(|(id, qty)| self.price_by_id[id as usize].expect("unknown product ID") * qty)
            .sum::<i32>() as f64;

        self.ctr = (self.ctr + 1) % self.n;

        if self.ctr == 0 {
            bill * self.discount_factor
        } else {
            bill
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Cashier;

    #[test]
    fn test_get_bill() {
        {
            let mut cashier = Cashier::new(
                3,
                50,
                vec![1, 2, 3, 4, 5, 6, 7],
                vec![100, 200, 300, 400, 300, 200, 100],
            );
            let orders = [
                (vec![1, 2], vec![1, 2], 500.0),
                (vec![3, 7], vec![10, 10], 4000.0),
                (vec![1, 2, 3, 4, 5, 6, 7], vec![1; 7], 800.0),
                (vec![4], vec![10], 4000.0),
                (vec![7, 3], vec![10, 10], 4000.0),
                (
                    vec![7, 5, 3, 1, 6, 4, 2],
                    vec![10, 10, 10, 9, 9, 9, 7],
                    7350.0,
                ),
                (vec![2, 3, 5], vec![5, 3, 2], 2500.0),
            ];
            for (index, (products, amounts, expected)) in orders.into_iter().enumerate() {
                assert_eq!(
                    cashier.get_bill(products, amounts),
                    expected,
                    "order {}",
                    index + 1
                );
            }
        }

        {
            let mut cashier = Cashier::new(1, 25, vec![200], vec![10]);
            assert_eq!(cashier.get_bill(vec![200], vec![1]), 7.5);
        }
    }
}

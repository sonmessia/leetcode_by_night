struct Cashier {
    n: i32, 
    customer_id: i32,
    discount: i32,
    product_prices: [i32; 201],
}


/** 
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl Cashier {

    fn new(n: i32, discount: i32, products: Vec<i32>, prices: Vec<i32>) -> Self {
        let mut product_prices = [0; 201];
        for i in 0..products.len() {
            product_prices[products[i] as usize] = prices[i];
        }

        Self {
            n,
            customer_id: 0,
            discount,
            product_prices,
        }
    }
    
    fn get_bill(&mut self, product: Vec<i32>, amount: Vec<i32>) -> f64 {
        let mut sum = 0;

        for i in 0..product.len() {
            sum += self.product_prices[product[i] as usize] * amount[i];
        }

        self.customer_id += 1;
        if self.customer_id % self.n == 0 {
            sum as f64 * (1.0 - self.discount as f64 / 100.0)
        } else {
            sum as f64
        }
    }
}

/**
 * Your Cashier object will be instantiated and called as such:
 * let obj = Cashier::new(n, discount, products, prices);
 * let ret_1: f64 = obj.get_bill(product, amount);
 */

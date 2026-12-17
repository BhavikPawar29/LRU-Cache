struct CacheConfig {
    max_capacity: usize,
    name: String,
}

struct Cache<'a, K, V> {
    config: &'a CacheConfig,
    items: Vec<(K, V)>,
    access_order: Vec<usize>,
}


impl <'a, K, V> Cache<'a, K, V> {
    fn new(config: &'a CacheConfig) -> Self {
        Cache { 
            config, 
            items: Vec::new(), 
            access_order: Vec::new(), 
        }
    }

    fn capacity(&self) -> usize {
        self.config.max_capacity
    }

    fn name(&self) ->&str {
        &self.config.name
    }

    fn bump(&mut self, index: usize){
        let pos = self.access_order.iter().position(|&i| i == index).unwrap();

        self.access_order.remove(pos);
        self.access_order.insert(0, index);
    }

    pub fn get(&mut self, key: &K) -> Option<&V> 
    where 
        K: PartialEq {
            // TODO : The get Method

    } 
}
use std::hash::Hash;
use std::marker::PhantomData;

pub struct ShardedMap<K, V> {
    _marker: PhantomData<(K, V)>,
}

impl<K, V> ShardedMap<K, V>
where
    K: Eq + Hash,
{
    pub fn new(_shards: usize) -> Self {
        // TODO: allocate N RwLock<HashMap<K, V>> shards
        todo!("ShardedMap::new")
    }

    pub fn insert(&self, _key: K, _value: V) -> Option<V> {
        // TODO: hash key to shard and insert
        todo!("ShardedMap::insert")
    }

    pub fn get_cloned(&self, _key: &K) -> Option<V>
    where
        V: Clone,
    {
        // TODO: hash key to shard and clone value
        todo!("ShardedMap::get_cloned")
    }

    pub fn remove(&self, _key: &K) -> Option<V> {
        // TODO: hash key to shard and remove
        todo!("ShardedMap::remove")
    }
}

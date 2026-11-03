use std::{
    any::{Any, TypeId},
    collections::HashMap,
    sync::{Arc, RwLock},
};

struct QueryCache<Ctx> {
    ctx: Ctx,
    /// Type erased queries over T.
    queries: RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>,
}
type QuerySet<Q: Query<Ctx>, Ctx> = RwLock<HashMap<<Q as Query<Ctx>>::Key, <Q as Query<Ctx>>::Res>>;
impl<Ctx> QueryCache<Ctx> {
    fn get_queryset<Q: Query<Ctx>>(&self) -> QuerySet<Q, Ctx> {
        todo!()
    }
    pub fn query<Q: Query<Ctx>>(&self, key: Q::Key) -> Q::Res {
        let tid = TypeId::of::<Q>();
        let binding = self.queries.read().unwrap();
        let Some(queries) = binding.get(&tid) else {
            drop(binding);
            let q = QuerySet::<Q, Ctx>::default();
            self.queries.write().unwrap().insert(tid, Arc::new(q) as _);
            return self.query::<Q>(key);
        };
        let queries: Arc<QuerySet<Q, Ctx>> =
            queries.clone().downcast().expect("Wrong inner query type!");
        let rqueries = queries.read().unwrap();
        if let Some(res) = rqueries.get(&key){
            return res.clone();
        }
        drop(rqueries);
        let res = Q::run(&self.ctx,key.clone());
        let mut rqueries = queries.write().unwrap();
        rqueries.insert(key, res.clone());
        res
    }
}
pub trait Query<Ctx>: 'static {
    type Key: Send + Sync + 'static + Clone + std::hash::Hash + Eq;
    type Res: Send + Sync + 'static + Clone;
    fn run(ctx: &Ctx, key: Self::Key) -> Self::Res;
}

use std::sync::Mutex;

pub use enumerable_tls::declare_enumerable_tls;
use enumerable_tls::{EnumerableTls, FreeIds, GlobalProvider, TlsRegistry};
pub use paste;

pub trait Monoid: Default + Clone {
    fn merge(&mut self, other: &Self);
}

impl Monoid for i32 {
    fn merge(&mut self, other: &Self) {
        *self += other;
    }
}

pub trait SyncMonoid: Default {
    type Value: Monoid;

    fn merge(&self, other: &Self::Value);

    fn load(&self) -> Self::Value;
}

impl<T: Monoid + Clone> SyncMonoid for Mutex<T> {
    type Value = T;

    fn merge(&self, other: &Self::Value) {
        let mut guard = self.lock().unwrap();
        guard.merge(other);
    }

    fn load(&self) -> Self::Value {
        self.lock().unwrap().clone()
    }
}

pub struct MonoidTls<
    T: Default + 'static,
    IdProvider: GlobalProvider<Mutex<FreeIds>>,
    TlsProvider: GlobalProvider<TlsRegistry<T>>,
> {
    tls: EnumerableTls<T, IdProvider, TlsProvider>,
}

impl<
    T: Default + 'static,
    IdProvider: GlobalProvider<Mutex<FreeIds>>,
    TlsProvider: GlobalProvider<TlsRegistry<T>>,
> Default for MonoidTls<T, IdProvider, TlsProvider>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<
    T: Default + 'static,
    IdProvider: GlobalProvider<Mutex<FreeIds>>,
    TlsProvider: GlobalProvider<TlsRegistry<T>>,
> MonoidTls<T, IdProvider, TlsProvider>
{
    pub fn new() -> Self {
        Self {
            tls: EnumerableTls::default(),
        }
    }
}

impl<
    T: SyncMonoid + 'static,
    IdProvider: GlobalProvider<Mutex<FreeIds>>,
    TlsProvider: GlobalProvider<TlsRegistry<T>>,
> MonoidTls<T, IdProvider, TlsProvider>
{
    pub fn merge(&self, other: &T::Value) {
        self.tls.modify(|value| value.merge(other));
    }

    pub fn get(&self) -> T::Value {
        let mut res: Option<T::Value> = None;
        self.tls.for_each(|other| {
            if let Some(value) = res.as_mut() {
                value.merge(&other.load());
            } else {
                res = Some(other.load());
            }
        });

        res.unwrap_or_default()
    }
}

#[macro_export]
macro_rules! declare_monoid_tls {
    ($Type:ty) => {
        $crate::paste::paste! {
            $crate::declare_enumerable_tls!([<MonoidTlsImpl $Type:camel>], $Type);

            type [<MonoidTls $Type:camel>] = $crate::MonoidTls<
                $Type,
                [<MonoidTlsImpl $Type:camel FreeIdsProvider>],
                [<MonoidTlsImpl $Type:camel TlsProvider>],
            >;
        }
    };
}

#[cfg(test)]
mod tests {
    use std::{sync::Mutex, thread};
    type MuI32 = Mutex<i32>;

    declare_monoid_tls!(MuI32);

    #[test]
    fn test() {
        let tls = MonoidTlsMuI32::new();
        tls.merge(&2);
        assert_eq!(tls.get(), 2);

        thread::scope(|s| {
            s.spawn(|| {
                tls.merge(&3);
                assert_eq!(tls.get(), 5);
            });
        });
    }
}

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
> Default for MonoidTls<T, IdProvider, TlsProvider> {
    fn default() -> Self {
        Self::new()
    }
}

impl<
    T: Default + 'static,
    IdProvider: GlobalProvider<Mutex<FreeIds>>,
    TlsProvider: GlobalProvider<TlsRegistry<T>>,
> MonoidTls<T, IdProvider, TlsProvider> {
    pub fn new() -> Self {
        Self { tls: EnumerableTls::default() }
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
            $crate::declare_enumerable_tls!([<MonoidTlsImpl $Type:upper>], $Type);

            type [<MonoidTls $Type:upper>] = $crate::MonoidTls<
                $Type,
                [<MonoidTlsImpl $Type:upper FreeIdsProvider>],
                [<MonoidTlsImpl $Type:upper TlsProvider>],
            >;
        }
    };
}

#[cfg(test)]
mod tests {
    declare_monoid_tls!(i32);

    #[test]
    fn test() {
        let _tls = MonoidTlsI32::new();
    }
}

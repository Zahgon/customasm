pub struct ItemRef<T>(
    pub usize,
    std::marker::PhantomData<*const T>);

impl<T> ItemRef<T>
{
    pub fn new(value: usize) -> Self
    { panic!("STUB: not implemented") }
}

impl<T> Clone for ItemRef<T>
{
    fn clone(&self) -> Self
    { panic!("STUB: not implemented") }
}

impl<T> Copy for ItemRef<T> {}

impl<T> PartialEq for ItemRef<T>
{
    fn eq(&self, other: &Self) -> bool
    { panic!("STUB: not implemented") }
}

impl<T> std::fmt::Debug for ItemRef<T>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result
    { panic!("STUB: not implemented") }
}
use crate::*;

//Product type
pub struct Product<X, Y>(PhantomData<X>, PhantomData<Y>);

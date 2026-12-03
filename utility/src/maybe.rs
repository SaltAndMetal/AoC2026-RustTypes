use crate::*;

//Maybe
pub struct Nothing;
pub struct Just<X>(PhantomData<X>);

pub trait UnwrapT {type Out;}
impl<X> UnwrapT for Just<X> {
    type Out = X;
}
pub type Unwrap<X> = <X as UnwrapT>::Out;

pub trait UnwrapOrT<B> {type Out;}
impl<B> UnwrapOrT<B> for Nothing {
    type Out = B;
}
impl<X, B> UnwrapOrT<B> for Just<X> {
    type Out = X;
}
pub type UnwrapOr<X, B> = <X as UnwrapOrT<B>>::Out;

pub trait MaybeConsT<X> {type Out;}
impl<X> MaybeConsT<X> for Nothing {
    type Out = Nothing;
}
impl<X, XS> MaybeConsT<X> for Just<XS> {
    type Out = Just<Cons<X, XS>>;
}
pub type MaybeCons<X, XS> = <XS as MaybeConsT<X>>::Out;

pub trait MaybeGetT<I> {type Out;}
impl<I> MaybeGetT<I> for Nothing {
    type Out = Nothing;
}
impl<T> MaybeGetT<Nothing> for Just<T>
{
    type Out = Nothing;
}
//Get already returns a Maybe, we flatmap it
impl<T, I> MaybeGetT<Just<I>> for Just<T>
where T: GetT<I>
{
    type Out = Get<T, I>;
}
pub type MaybeGet<T, I> = <T as MaybeGetT<I>>::Out;

pub trait IsJustT {type Out;}
impl IsJustT for Nothing {
    type Out = False;
}
impl<X> IsJustT for Just<X> {
    type Out = True;
}
pub type IsJust<X> = <X as IsJustT>::Out;

pub trait IsNothingT {type Out;}
impl IsNothingT for Nothing {
    type Out = True;
}
impl<X> IsNothingT for Just<X> {
    type Out = False;
}
pub type IsNothing<X> = <X as IsNothingT>::Out;

pub trait MaybeBTreeRemoveT<I> {type Out;}
impl<I> MaybeBTreeRemoveT<I> for Nothing {
    type Out = Nothing;
}
impl<T, I> MaybeBTreeRemoveT<I> for Just<T>
where T: BTreeRemoveT<I>
{
    type Out = Just<BTreeRemove<T, I>>;
}
pub type MaybeBTreeRemove<T, I> = <T as MaybeBTreeRemoveT<I>>::Out;

pub trait MaybeGetExtremeT<C> {type Out;}
impl<C> MaybeGetExtremeT<C> for Nothing {
    type Out = Nothing;
}
//Get already returns a Maybe, we flatmap it
impl<T, C> MaybeGetExtremeT<C> for Just<T>
where T: GetExtremeT<C>
{
    type Out = GetExtreme<T, C>;
}
pub type MaybeGetExtreme<T, C> = <T as MaybeGetExtremeT<C>>::Out;

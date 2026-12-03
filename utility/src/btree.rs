use crate::*;

//All types are Maybe
pub struct BTreeNode<X, L, R>(PhantomData<X>, PhantomData<L>, PhantomData<R>);

//Gets the element at the path specified
//Returns Nothing if node does not exist or hold data
//Returns Just data otherwise
pub trait GetT<I> {type Out;}
impl<X, L, R> GetT<E> for BTreeNode<X, L, R> {
    type Out = X;
}
impl<X, R, N> GetT<Cons<B0, N>> for BTreeNode<X, Nothing, R> {
    type Out = Nothing;
}
impl<X, L, N> GetT<Cons<B1, N>> for BTreeNode<X, L, Nothing> {
    type Out = Nothing;
}
impl<L, R, N, X> GetT<Cons<B0, N>> for BTreeNode<X, Just<L>, R>
where L: GetT<N>
{

    type Out = Get<L, N>;
}
impl<L, R, N, X> GetT<Cons<B1, N>> for BTreeNode<X, L, Just<R>>
where R: GetT<N>
{
    type Out = Get<R, N>;
}
pub type Get<T, I> = <T as GetT<I>>::Out;

//Returns an updated tree
//Creates all required parents
pub trait PutT<I, X> {type Out;}
impl<U, X, L, R> PutT<E, X> for BTreeNode<U, L, R> {
    type Out = BTreeNode<Just<X>, L, R>;
}
impl<U, N, X, R> PutT<Cons<B0, N>, X> for BTreeNode<U, Nothing, R>
where BTreeNode<Nothing, Nothing, Nothing>: PutT<N, X>
{
    type Out = BTreeNode<U, Just<Put<BTreeNode<Nothing, Nothing, Nothing>, N, X>>, R>;
}
impl<U, N, X, L> PutT<Cons<B1, N>, X> for BTreeNode<U, L, Nothing>
where BTreeNode<Nothing, Nothing, Nothing>: PutT<N, X>
{
    type Out = BTreeNode<U, L, Just<Put<BTreeNode<Nothing, Nothing, Nothing>, N, X>>>;
}
impl<U, N, X, L, R> PutT<Cons<B0, N>, X> for BTreeNode<U, Just<L>, R>
where L: PutT<N, X>
{
    type Out = BTreeNode<U, Just<Put<L, N, X>>, R>;
}
impl<U, N, X, L, R> PutT<Cons<B1, N>, X> for BTreeNode<U, L, Just<R>>
where R: PutT<N, X>
{
    type Out = BTreeNode<U, L, Just<Put<R, N, X>>>;
}
pub type Put<T, I, X> = <T as PutT<I, X>>::Out;

//Returns an updated tree
//Fails silently at invalid path, returning original tree
pub trait BTreeRemoveT<I> {type Out;}
impl<U, L, R> BTreeRemoveT<E> for BTreeNode<U, L, R> {
    type Out = BTreeNode<Nothing, L, R>;
}
impl<U, N, L, R> BTreeRemoveT<Cons<B0, N>> for BTreeNode<U, L, R>
where L: MaybeBTreeRemoveT<N>
{
    type Out = BTreeNode<U, MaybeBTreeRemove<L, N>, R>;
}
impl<U, N, L, R> BTreeRemoveT<Cons<B1, N>> for BTreeNode<U, L, R>
where R: MaybeBTreeRemoveT<N>
{
    type Out = BTreeNode<U, L, MaybeBTreeRemove<R, N>>;
}
pub type BTreeRemove<T, I> = <T as BTreeRemoveT<I>>::Out;

//Helper
//Takes in 3 numbers, 3 indices, and a desired comparison C (greater or lesser)
//The numbers and indices are Maybe types
//Returns the option that's the most C
//And isn't Nothing
//If all are Nothing, return Nothing
//Ties are broken to the left
pub trait CmpSelectT<X, L, R, IX, IL, IR> {type Out;}
impl<IX, IL, IR, C> CmpSelectT<Nothing, Nothing, Nothing, IX, IL, IR> for C {
    type Out = Nothing;
}
impl<L, IX, IL, IR, C> CmpSelectT<Nothing, Just<L>, Nothing, IX, IL, IR> for C {
    type Out = IL;
}
impl<R, IX, IL, IR, C> CmpSelectT<Nothing, Nothing, Just<R>, IX, IL, IR> for C {
    type Out = IR;
}
impl<CLR, B, NB, L, R, IX, IL, IR, C> CmpSelectT<Nothing, Just<L>, Just<R>, IX, IL, IR> for C
where R: CmpT<L, Out = CLR>,
      CLR: IsRelationT<C, Out = B>,
      B: NotT<Out = NB>,
      NB: IfElseT<IL, IR>
{
    type Out = IfElse<
        Not<IsRelation<Cmp<R, L>, C>>,
        IL,
        IR
    >;
}
impl<X, IX, IL, IR, C> CmpSelectT<Just<X>, Nothing, Nothing, IX, IL, IR> for C {
    type Out = IX;
}
impl<CLX, B, NB, X, L, IX, IL, IR, C> CmpSelectT<Just<X>, Just<L>, Nothing, IX, IL, IR> for C
where L: CmpT<X, Out = CLX>,
      CLX: IsRelationT<C, Out = B>,
      B: NotT<Out = NB>,
      NB: IfElseT<IX, IL>
{
    type Out = IfElse<
        Not<IsRelation<Cmp<L, X>, C>>,
        IX,
        IL
    >;
}
impl<CXR, B, NB, X, R, IX, IL, IR, C> CmpSelectT<Just<X>, Nothing, Just<R>, IX, IL, IR> for C
where R: CmpT<X, Out = CXR>,
      CXR: IsRelationT<C, Out = B>,
      B: NotT<Out = NB>,
      NB: IfElseT<IX, IR>
{
    type Out = IfElse<
        Not<IsRelation<Cmp<R, X>, C>>,
        IX,
        IR
    >;
}
impl<CXL, CXR, BL, BR, BLR, NBLR, ILR, X, L, R, IX, IL, IR, C> CmpSelectT<Just<X>, Just<L>, Just<R>, IX, IL, IR> for C
where 
      L: CmpT<X, Out = CXL>,
      CXL: IsRelationT<C, Out = BL>,
      R: CmpT<X, Out = CXR>,
      CXR: IsRelationT<C, Out = BR>,
      BL: OrT<BR, Out = BLR>,
      BLR: NotT<Out = NBLR>,
      C: CmpSelectT<Nothing, Just<L>, Just<R>, IX, IL, IR, Out = ILR>,
      NBLR: IfElseT<IX, ILR>
{
    type Out = IfElse<
        Not<Or<
            IsRelation<Cmp<L, X>, C>,
            IsRelation<Cmp<R, X>, C>
        >>,
        IX,
        CmpSelect<Nothing, Just<L>, Just<R>, IX, IL, IR, C>
    >;
}
pub type CmpSelect<X, L, R, IX, IL, IR, C> = <C as CmpSelectT<X, L, R, IX, IL, IR>>::Out;

//Prefers values near the root and lefter values over righter ones
//Returns the index, not the value
//Returns Nothing for a tree with no values
//Gets maximum when C = Greater, minimum when C = Lesser
pub trait GetExtremeT<C> {type Out;}
impl<MIL, MIR, ML, MR, CMIL, CMIR, X, L, R, C> GetExtremeT<C> for BTreeNode<X, L, R>
where L: MaybeGetExtremeT<C, Out = MIL>,
      R: MaybeGetExtremeT<C, Out = MIR>,
      L: MaybeGetT<MIL, Out = ML>,
      R: MaybeGetT<MIR, Out = MR>,
      MIL: MaybeConsT<B0, Out = CMIL>,
      MIR: MaybeConsT<B1, Out = CMIR>,
      C: CmpSelectT<X, ML, MR, Just<E>, CMIL, CMIR>

{
    type Out = CmpSelect<X, ML, MR, Just<E>, MaybeCons<B0, MIL>, MaybeCons<B1, MIR>, C>;
}
pub type GetExtreme<T, C> = <T as GetExtremeT<C>>::Out;

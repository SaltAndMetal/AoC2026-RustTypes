#![allow(dead_code)]
#![recursion_limit = "32768"]

mod input;
use input::Input;

use utility::*;


//Converts input as a string to a list of integers
trait ParseInputT {type Out;}
impl<A, B, C, S> ParseInputT for Cons<A, Cons<B, Cons<C, Cons<CEndLine, S>>>>
    where Cons<A, Cons<B, Cons<C, E>>>: StrToInt3,
          S: ParseInputT
{
    type Out = Cons<<Cons<A, Cons<B, Cons<C, E>>> as StrToInt3>::Out, <S as ParseInputT>::Out>;
}
impl ParseInputT for E {
    type Out = E;
}
type ParseInput<I> = <I as ParseInputT>::Out;


//Little helper to increment a Maybe Int
//With Nothing treated as 0
trait IncMaybeT {type Out;}
impl IncMaybeT for Nothing {
    type Out = Cons<B1, E>;
}
impl<N: IncT> IncMaybeT for Just<N> {
    type Out = Inc<N>;
}
type IncMaybe<X> = <X as IncMaybeT>::Out;

//Counts the integers into a frequency BTree
//As the integers are less than 1000
//They must have less than 10 binary digits
//So we renormalise the lengths to 10
//As the BTree index cares about leading 0s
trait CountIntsT {type PriorTree; type PaddedX; type Out;}
impl CountIntsT for E {
    type PriorTree = ();
    type PaddedX = ();
    type Out = BTreeNode<Nothing, Nothing, Nothing>;
}
impl<PT, PX, G, IM, X, XS> CountIntsT for Cons<X, XS>
where XS: CountIntsT<Out = PT>,
      X: MakeLengthT<BTen, Out = PX>,
      PT: GetT<PX, Out = G>,
      G: IncMaybeT<Out = IM>,
      PT: PutT<PX, IM>
{
    type PriorTree = CountInts<XS>;
    type PaddedX    = MakeLength<X, BTen>;
    type Out = Put<Self::PriorTree, Self::PaddedX, IncMaybe<Get<Self::PriorTree, Self::PaddedX>>>;
}
type CountInts<X> = <X as CountIntsT>::Out;

//Takes in the binary tree of counts
trait PartOneSolutionT {type Out;}
impl<MBig1, Big1, INB1, MBig2, Big2, INB1B2, MBig3, Big3, Big2Big3, I> PartOneSolutionT for I
where I: GetExtremeT<Greater, Out = MBig1>,
      MBig1: UnwrapT<Out = Big1>,
      I: RemoveT<Big1, Out = INB1>,
      INB1: GetExtremeT<Greater, Out = MBig2>,
      MBig2: UnwrapT<Out = Big2>,
      INB1: RemoveT<Big2, Out = INB1B2>,
      INB1B2: GetExtremeT<Greater, Out = MBig3>,
      MBig3: UnwrapT<Out = Big3>,
      Big2: MulT<Big3, Out = Big2Big3>,
      Big1: MulT<Big2Big3>
{
    type Out = Mul<Big1, Mul<Big2, Big3>>;
}
type PartOneSolution<I> = <I as PartOneSolutionT>::Out;

//Takes in the binary tree of counts
trait PartTwoSolutionT {type Out;}
impl<MSmall1, Small1, INB1, MSmall2, Small2, INB1B2, MSmall3, Small3, Small2Small3, I> PartTwoSolutionT for I
where I: GetExtremeT<Lesser, Out = MSmall1>,
      MSmall1: UnwrapT<Out = Small1>,
      I: RemoveT<Small1, Out = INB1>,
      INB1: GetExtremeT<Lesser, Out = MSmall2>,
      MSmall2: UnwrapT<Out = Small2>,
      INB1: RemoveT<Small2, Out = INB1B2>,
      INB1B2: GetExtremeT<Lesser, Out = MSmall3>,
      MSmall3: UnwrapT<Out = Small3>,
      Small2: MulT<Small3, Out = Small2Small3>,
      Small1: MulT<Small2Small3>
{
    type Out = Mul<Small1, Mul<Small2, Small3>>;
}
type PartTwoSolution<I> = <I as PartTwoSolutionT>::Out;

trait RunT {type Out;}
impl<PI, CPI, I> RunT for I
where I: ParseInputT<Out = PI>,
      PI: CountIntsT<Out = CPI>,
      CPI: PartOneSolutionT
         + PartTwoSolutionT,
{
    type Out = Product<
        PartOneSolution<CPI>,
        PartTwoSolution<CPI>
        >;
}
type Run<I> = <I as RunT>::Out;

fn show() -> Run<Input> {}

fn main(){}

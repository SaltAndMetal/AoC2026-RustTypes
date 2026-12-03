#![allow(dead_code)]
#![recursion_limit = "32768"]

mod input;
use input::Input;

use utility::*;

trait ColourToNumberT {type Out;}
impl ColourToNumberT for CR {
    type Out = BZero;
}
impl ColourToNumberT for CO {
    type Out = BOne;
}
impl ColourToNumberT for CY {
    type Out = BTwo;
}
impl ColourToNumberT for CG {
    type Out = BThree;
}
impl ColourToNumberT for CB {
    type Out = BFour;
}
impl ColourToNumberT for CV {
    type Out = BFive;
}
type ColourToNumber<X> = <X as ColourToNumberT>::Out;

trait ColourStrToNumbersT {type Out;}
impl ColourStrToNumbersT for Cons<CEndLine, E> {
    type Out = E;
}
impl<C, CS> ColourStrToNumbersT for Cons<C, CS>
where C: ColourToNumberT,
      CS: ColourStrToNumbersT
{
    type Out = Cons<ColourToNumber<C>, ColourStrToNumbers<CS>>;
}
type ColourStrToNumbers<X> = <X as ColourStrToNumbersT>::Out;

trait PartOneSolutionT {type Out;}
impl<NS> PartOneSolutionT for NS
where NS: PartOneSolutionHT<BZero, BZero>
{
    type Out = PartOneSolutionH<BZero, BZero, NS>;
}
type PartOneSolution<NS> = <NS as PartOneSolutionT>::Out;

//C and P are current colour (as integer) and position
trait PartOneSolutionHT<C, P> {type Out;}
impl<C, P> PartOneSolutionHT<C, P> for E {
    type Out = P;
}
impl<B, ZOr6, ZOr6N, ZOr6NC, ZOr6NCP, C, P, N, NS> PartOneSolutionHT<C, P> for Cons<N, NS>
where N: CmpT<C>,
      Cmp<N, C>: IsRelationT<Greater, Out = B>,
      B: IfElseT<BZero, BSix, Out = ZOr6>,
      N: AddT<ZOr6, Out = ZOr6N>,
      ZOr6N: SubT<C, Out = ZOr6NC>,
      P: AddT<ZOr6NC, Out = ZOr6NCP>,
      NS: PartOneSolutionHT<N, ZOr6NCP>
      
{
    type Out = PartOneSolutionH<
        N,
        Add<P,
            Sub<
                Add<N,
                    IfElse<
                        IsRelation<Cmp<N, C>, Greater>,
                        BZero,
                        BSix
                    >
                >,
            C>
        >,
        NS
    >;
}
type PartOneSolutionH<C, P, NS> = <NS as PartOneSolutionHT<C, P>>::Out;

trait RemoveZerosT {type Out;}
impl RemoveZerosT for E {
    type Out = E;
}
impl<N, NS> RemoveZerosT for Cons<N, NS>
    where N: IsZeroT,
          Cons<N, NS>: RemoveZerosHT<IsZero<N>>
{
    type Out = RemoveZerosH<IsZero<N>, Cons<N, NS>>;
}
type RemoveZeros<NS> = <NS as RemoveZerosT>::Out;

trait RemoveZerosHT<Z> {type Out;}
impl<Z> RemoveZerosHT<Z> for E {
    type Out = E;
}
impl<N, NS> RemoveZerosHT<True> for Cons<N, NS>
where NS: RemoveZerosT
{
    type Out = RemoveZeros<NS>;
}
impl<N, NS> RemoveZerosHT<False> for Cons<N, NS>
where NS: RemoveZerosT
{
    type Out = Cons<N, RemoveZeros<NS>>;
}
type RemoveZerosH<Z, NS> = <NS as RemoveZerosHT<Z>>::Out;

trait MinNonZeroNumOrSixT {type Out;}
impl<ZNS, Small, NS> MinNonZeroNumOrSixT for NS
where NS: RemoveZerosT<Out = ZNS>,
      ZNS: ExtremeT<Lesser, Out = Small>,
      Small: UnwrapOrT<BSix>
{
    type Out = UnwrapOr<Extreme<RemoveZeros<NS>, Lesser>, BSix>;
}
type MinNonZeroNumOrSix<NS> = <NS as MinNonZeroNumOrSixT>::Out;


trait PartTwoSolutionT {type Out;}
impl<MNS, SLNS, LSNSMNS, NS> PartTwoSolutionT for NS
where NS: MinNonZeroNumOrSixT<Out = MNS>,
      NS: LenT,
      BSix: MulT<Len<NS>, Out = SLNS>,
      SLNS: AddT<MNS, Out = LSNSMNS>,
      LSNSMNS: SubT<BSix>
{
    type Out =
        Sub<
            Add<
                Mul<BSix, Len<NS>>,
                MinNonZeroNumOrSix<NS>
        >,
        BSix
    >;
}
type PartTwoSolution<NS> = <NS as PartTwoSolutionT>::Out;

trait RunT {type Out;}
impl<I, NS> RunT for I
where I: ColourStrToNumbersT<Out = NS>,
      NS: PartOneSolutionT
        + PartTwoSolutionT
{
    type Out = Product<
        PartOneSolution<NS>,
        PartTwoSolution<NS>
        >;
}
type Run<I> = <I as RunT>::Out;

fn show() -> Run<Input> {}

fn main() {}

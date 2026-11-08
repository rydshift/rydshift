// The `LocalKey` namespace: exactly the functions generated code reaches through it.
export {
	newLocalKey as new,
	newConstantLocalKey as newConstant,
	withKey as with,
	tryWith,
	setCell,
	get,
	takeCellKey as takeCell,
	replaceCellKey as replaceCell,
	update,
	setRefCell,
	takeRefCellKey as takeRefCell,
	replaceRefCellKey as replaceRefCell,
	withBorrow,
	withBorrowMut,
	withBorrowMutObject,
} from "../local.ts";

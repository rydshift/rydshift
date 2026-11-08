// Tuple `Clone` witnesses that drop earlier cloned fields if a later clone panics.

public struct TupleClone8<
    Field0: CloneWitness, Field1: CloneWitness, Field2: CloneWitness, Field3: CloneWitness, Field4: CloneWitness, Field5: CloneWitness, Field6: CloneWitness, Field7: CloneWitness,
    Glue0: DropGlue, Glue1: DropGlue, Glue2: DropGlue, Glue3: DropGlue, Glue4: DropGlue, Glue5: DropGlue, Glue6: DropGlue
>: CloneWitness
where Glue0.Value == Field0.Value, Glue1.Value == Field1.Value, Glue2.Value == Field2.Value, Glue3.Value == Field3.Value, Glue4.Value == Field4.Value, Glue5.Value == Field5.Value, Glue6.Value == Field6.Value {
    public typealias Value = (Field0.Value, Field1.Value, Field2.Value, Field3.Value, Field4.Value, Field5.Value, Field6.Value, Field7.Value)

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        let cloned0 = try Field0.clone(value.0, at: StdLocations.current.library.tupleCloneField)
        let cloned1: Field1.Value
        do {
            cloned1 = try Field1.clone(value.1, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned2: Field2.Value
        do {
            cloned2 = try Field2.clone(value.2, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned3: Field3.Value
        do {
            cloned3 = try Field3.clone(value.3, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned4: Field4.Value
        do {
            cloned4 = try Field4.clone(value.4, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned5: Field5.Value
        do {
            cloned5 = try Field5.clone(value.5, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned6: Field6.Value
        do {
            cloned6 = try Field6.clone(value.6, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned7: Field7.Value
        do {
            cloned7 = try Field7.clone(value.7, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue6.drop(cloned6)
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        return (cloned0, cloned1, cloned2, cloned3, cloned4, cloned5, cloned6, cloned7)
    }
}

public struct TupleClone9<
    Field0: CloneWitness, Field1: CloneWitness, Field2: CloneWitness, Field3: CloneWitness, Field4: CloneWitness, Field5: CloneWitness, Field6: CloneWitness, Field7: CloneWitness, Field8: CloneWitness,
    Glue0: DropGlue, Glue1: DropGlue, Glue2: DropGlue, Glue3: DropGlue, Glue4: DropGlue, Glue5: DropGlue, Glue6: DropGlue, Glue7: DropGlue
>: CloneWitness
where Glue0.Value == Field0.Value, Glue1.Value == Field1.Value, Glue2.Value == Field2.Value, Glue3.Value == Field3.Value, Glue4.Value == Field4.Value, Glue5.Value == Field5.Value, Glue6.Value == Field6.Value, Glue7.Value == Field7.Value {
    public typealias Value = (Field0.Value, Field1.Value, Field2.Value, Field3.Value, Field4.Value, Field5.Value, Field6.Value, Field7.Value, Field8.Value)

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        let cloned0 = try Field0.clone(value.0, at: StdLocations.current.library.tupleCloneField)
        let cloned1: Field1.Value
        do {
            cloned1 = try Field1.clone(value.1, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned2: Field2.Value
        do {
            cloned2 = try Field2.clone(value.2, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned3: Field3.Value
        do {
            cloned3 = try Field3.clone(value.3, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned4: Field4.Value
        do {
            cloned4 = try Field4.clone(value.4, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned5: Field5.Value
        do {
            cloned5 = try Field5.clone(value.5, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned6: Field6.Value
        do {
            cloned6 = try Field6.clone(value.6, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned7: Field7.Value
        do {
            cloned7 = try Field7.clone(value.7, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue6.drop(cloned6)
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned8: Field8.Value
        do {
            cloned8 = try Field8.clone(value.8, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue7.drop(cloned7)
                try Glue6.drop(cloned6)
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        return (cloned0, cloned1, cloned2, cloned3, cloned4, cloned5, cloned6, cloned7, cloned8)
    }
}

public struct TupleClone10<
    Field0: CloneWitness, Field1: CloneWitness, Field2: CloneWitness, Field3: CloneWitness, Field4: CloneWitness, Field5: CloneWitness, Field6: CloneWitness, Field7: CloneWitness, Field8: CloneWitness, Field9: CloneWitness,
    Glue0: DropGlue, Glue1: DropGlue, Glue2: DropGlue, Glue3: DropGlue, Glue4: DropGlue, Glue5: DropGlue, Glue6: DropGlue, Glue7: DropGlue, Glue8: DropGlue
>: CloneWitness
where Glue0.Value == Field0.Value, Glue1.Value == Field1.Value, Glue2.Value == Field2.Value, Glue3.Value == Field3.Value, Glue4.Value == Field4.Value, Glue5.Value == Field5.Value, Glue6.Value == Field6.Value, Glue7.Value == Field7.Value, Glue8.Value == Field8.Value {
    public typealias Value = (Field0.Value, Field1.Value, Field2.Value, Field3.Value, Field4.Value, Field5.Value, Field6.Value, Field7.Value, Field8.Value, Field9.Value)

    public static func clone(_ value: Value, at location: Location) throws(Panic) -> Value {
        let cloned0 = try Field0.clone(value.0, at: StdLocations.current.library.tupleCloneField)
        let cloned1: Field1.Value
        do {
            cloned1 = try Field1.clone(value.1, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned2: Field2.Value
        do {
            cloned2 = try Field2.clone(value.2, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned3: Field3.Value
        do {
            cloned3 = try Field3.clone(value.3, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned4: Field4.Value
        do {
            cloned4 = try Field4.clone(value.4, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned5: Field5.Value
        do {
            cloned5 = try Field5.clone(value.5, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned6: Field6.Value
        do {
            cloned6 = try Field6.clone(value.6, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned7: Field7.Value
        do {
            cloned7 = try Field7.clone(value.7, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue6.drop(cloned6)
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned8: Field8.Value
        do {
            cloned8 = try Field8.clone(value.8, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue7.drop(cloned7)
                try Glue6.drop(cloned6)
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        let cloned9: Field9.Value
        do {
            cloned9 = try Field9.clone(value.9, at: StdLocations.current.library.tupleCloneField)
        } catch let panic {
            Panics.unwinding(panic) { () throws(Panic) in
                try Glue8.drop(cloned8)
                try Glue7.drop(cloned7)
                try Glue6.drop(cloned6)
                try Glue5.drop(cloned5)
                try Glue4.drop(cloned4)
                try Glue3.drop(cloned3)
                try Glue2.drop(cloned2)
                try Glue1.drop(cloned1)
                try Glue0.drop(cloned0)
            }
            throw panic
        }
        return (cloned0, cloned1, cloned2, cloned3, cloned4, cloned5, cloned6, cloned7, cloned8, cloned9)
    }
}



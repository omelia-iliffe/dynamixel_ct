//! The [`model!`] macro definition.
//!

/// The [`model!`] macro is used to define the control table for a specific model.
/// It creates a `REGISTERS` slice of every register in the model, and (with `std`) a
/// static HashMap of them.
macro_rules! model {
    (@BASE_MODEL {$($reg:ident : $addr:expr, $len:expr, $access:expr, $area:expr, $unit:expr,)+}) => {
        pastey::paste!{
            // `table()`/`TABLE` back the dynamic `ControlTable` lookup, which only reaches
            // the model-group structs; the per-variant structs are used statically, so
            // their generated table accessor is legitimately unused.
            #[cfg(feature = "std")]
            #[allow(dead_code)]
            pub(crate) static TABLE: std::sync::LazyLock<std::collections::HashMap<Register, RegisterData>> =
                std::sync::LazyLock::new(|| BASE_REGISTERS.iter().cloned().collect());

            const BASE_REGISTERS: &[(Register, RegisterData)] = &[
                $(
                    (Register::$reg, [<BASE_ $reg:snake:upper>]),
                )+
            ];

            const fn base_get(register: Register) -> Option<RegisterData> {
                match register {
                    $(
                        Register::$reg => Some([<BASE_ $reg:snake:upper>]),
                    )+
                    _ => None,
                }
            }

            $(
                const [< BASE_ $reg:snake:upper>]: RegisterData =
                    RegisterData::new($addr, $len, $access, $area, $unit);

            )+
        }
    };
    (@MODEL $model:ident {$($reg:ident : $addr:expr, $len:expr, $access:expr, $area:expr, $unit:expr,)+}) => {
        pastey::paste! {
            #[doc = "The Control Table for the " $model " models."]
            pub struct $model;

            impl $model {

                #[cfg(feature = "std")]
                #[allow(dead_code)]
                pub(crate) fn table() -> &'static std::collections::HashMap<Register, RegisterData> {
                    &*TABLE
                }

                #[doc = "Every register in the " $model " control table with its [`RegisterData`], in table order."]
                pub const REGISTERS: &'static [(Register, RegisterData)] = BASE_REGISTERS;

                #[doc = "return the [`RegisterData`] for this register. Returns an `Option` as the register may not present for this model"]
                pub const fn get(register: Register) -> Option<RegisterData> {
                    base_get(register)
                }

                $(
                    #[doc = "[`RegisterData`] for [`Register::" $reg "`]"]
                    pub const [<$reg:snake:upper>]: RegisterData = {
                        [<BASE_ $reg:snake:upper>]
                    };
                )+
            }
        }

    };
    ($($model:ident),+ => $registers:tt  ) => {
        use $crate::RegisterData;
        use $crate::Register;
        #[allow(unused_imports)]
        use $crate::{Access, Area, Unit, UnitScale};
        model!(@BASE_MODEL $registers);

        $(
            model!(@MODEL $model $registers);
        )+
    }
}

pub(crate) use model;

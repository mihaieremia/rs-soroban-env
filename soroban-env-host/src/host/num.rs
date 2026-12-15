#[macro_export]
macro_rules! impl_wrapping_obj_from_num {
    ($host_fn: ident, $hot: ty, $obj: ty, $num: ty) => {
        fn $host_fn(&self, _vmcaller: &mut VmCaller<Host>, u: $num) -> Result<$obj, HostError> {
            self.add_host_object(<$hot>::from(u))
        }
    };
}

#[macro_export]
macro_rules! impl_wrapping_obj_to_num {
    ($host_fn: ident, $data: ty, $obj: ty, $num: ty) => {
        fn $host_fn(&self, _vmcaller: &mut VmCaller<Host>, obj: $obj) -> Result<$num, HostError> {
            self.visit_obj(obj, |t: &$data| Ok(t.metered_clone(self)?.into()))
        }
    };
}

#[macro_export]
macro_rules! impl_bignum_host_fns {
    // Exponents and shift counts are inline u32s. For object operands,
    // avoid the generic conversion that reads four 64-bit pieces through Env.
    (@read $host:ident, $val:ident, $num:ty, checked_pow) => { u32::from($val) };
    (@read $host:ident, $val:ident, $num:ty, checked_shl) => { u32::from($val) };
    (@read $host:ident, $val:ident, $num:ty, checked_shr) => { u32::from($val) };
    (@read $host:ident, $val:ident, $num:ty $(, $method:ident)?) => {
        if $val.to_val().is_object() {
            $host.visit_obj($val.try_into()?, |n: &$num| Ok(*n))?
        } else {
            $val.to_val().try_into_val($host)?
        }
    };
    (@core $host: ident, $lhs_val: ident, $rhs_val: ident, $maybe_res: ident,
           $method: ident, $num: ty, $cost: ident) => {
        $host.charge_budget(ContractCostType::$cost, None)?;
        let lhs: $num = impl_bignum_host_fns!(@read $host, $lhs_val, $num);
        let rhs = impl_bignum_host_fns!(@read $host, $rhs_val, $num, $method);
        $maybe_res = lhs.$method(rhs);
    };
    ($host_fn: ident, $method: ident, $num: ty, $valty: ty, $operand_valty: ty, $cost: ident) => {
        fn $host_fn(
            &self,
            _vmcaller: &mut VmCaller<Self::VmUserState>,
            lhs_val: $valty,
            rhs_val: $operand_valty,
        ) -> Result<$valty, Self::Error> {
            let host = self;
            let maybe_res: Option<$num>;
            impl_bignum_host_fns!(@core host, lhs_val, rhs_val, maybe_res,
                                         $method, $num, $cost);
            let res = maybe_res.ok_or_else(|| {
                host.err(
                    ScErrorType::Object,
                    ScErrorCode::ArithDomain,
                    "overflow has occurred",
                    &[lhs_val.to_val(), rhs_val.to_val()],
                )
            })?;
            Ok(res.try_into_val(host)?)
        }
    };
    ($host_fn: ident, $method: ident, $num: ty, $valty: ty, $operand_valty: ty, $cost: ident, checked) => {
        fn $host_fn(
            &self,
            _vmcaller: &mut VmCaller<Self::VmUserState>,
            lhs_val: $valty,
            rhs_val: $operand_valty,
        ) -> Result<Val, Self::Error> {
            let host = self;
            let maybe_res: Option<$num>;
            impl_bignum_host_fns!(@core host, lhs_val, rhs_val, maybe_res,
                                         $method, $num, $cost);
            match maybe_res {
                Some(res) => {
                    let v: $valty = res.try_into_val(host)?;
                    Ok(v.to_val())
                }
                None => Ok(Val::VOID.to_val()),
            }
        }
    };
}

#[macro_export]
macro_rules! impl_bls12_381_fr_arith_host_fns {
    ($host_fn: ident, $method: ident) => {
        fn $host_fn(
            &self,
            _vmcaller: &mut VmCaller<Self::VmUserState>,
            lhs: U256Val,
            rhs: U256Val,
        ) -> Result<U256Val, Self::Error> {
            let mut lhs = self.fr_from_u256val(lhs)?;
            let rhs = self.fr_from_u256val(rhs)?;
            self.$method(&mut lhs, &rhs)?;
            self.fr_to_u256val(lhs)
        }
    };
}

#[macro_export]
macro_rules! impl_bn254_fr_arith_host_fns {
    ($host_fn: ident, $method: ident) => {
        fn $host_fn(
            &self,
            _vmcaller: &mut VmCaller<Self::VmUserState>,
            lhs: U256Val,
            rhs: U256Val,
        ) -> Result<U256Val, Self::Error> {
            let mut lhs = self.bn254_fr_from_u256val(lhs)?;
            let rhs = self.bn254_fr_from_u256val(rhs)?;
            self.$method(&mut lhs, &rhs)?;
            self.bn254_fr_to_u256val(lhs)
        }
    };
}

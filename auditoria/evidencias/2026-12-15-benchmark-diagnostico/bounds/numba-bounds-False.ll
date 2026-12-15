; ModuleID = 'scan'
source_filename = "<string>"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.const.scan = internal constant [5 x i8] c"scan\00"
@_ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE = common local_unnamed_addr global ptr null
@".const.missing Environment: _ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE" = internal constant [164 x i8] c"missing Environment: _ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE\00"
@PyExc_TypeError = external global i8
@".const.can't unbox array from PyObject into native value.  The object maybe of a different type" = internal constant [89 x i8] c"can't unbox array from PyObject into native value.  The object maybe of a different type\00"
@_Py_NoneStruct = external global i8
@PyExc_RuntimeError = external global i8

; Function Attrs: nofree norecurse nosync nounwind memory(argmem: readwrite)
define noundef i32 @_ZN13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr noalias nocapture writeonly %retptr, ptr noalias nocapture readnone %excinfo, ptr nocapture readnone %arg.data.0, ptr nocapture readnone %arg.data.1, i64 %arg.data.2, i64 %arg.data.3, ptr nocapture readonly %arg.data.4, i64 %arg.data.5.0, i64 %arg.data.5.1, i64 %arg.data.6.0, i64 %arg.data.6.1, i64 %arg.n, ptr nocapture readnone %arg.out.0, ptr nocapture readnone %arg.out.1, i64 %arg.out.2, i64 %arg.out.3, ptr nocapture writeonly %arg.out.4, i64 %arg.out.5.0, i64 %arg.out.6.0) local_unnamed_addr #0 {
B0.endif:
  %.137207.not = icmp slt i64 %arg.data.5.0, 1
  br i1 %.137207.not, label %B234, label %B56.endif.lr.ph

B56.endif.lr.ph:                                  ; preds = %B0.endif
  %.319190.not = icmp slt i64 %arg.n, 1
  br i1 %.319190.not, label %B56.endif.preheader, label %B56.endif.us.preheader

B56.endif.us.preheader:                           ; preds = %B56.endif.lr.ph
  %xtraiter = and i64 %arg.n, 3
  %unroll_iter = and i64 %arg.n, 9223372036854775804
  %scevgep = getelementptr i8, ptr %arg.data.4, i64 544
  %0 = shl i64 %arg.data.5.1, 3
  br label %B56.endif.us

B56.endif.preheader:                              ; preds = %B56.endif.lr.ph
  %1 = shl nuw i64 %arg.data.5.0, 3
  tail call void @llvm.memset.p0.i64(ptr align 8 %arg.out.4, i8 0, i64 %1, i1 false)
  br label %B234

B56.endif.us:                                     ; preds = %B56.endif.us.preheader, %B102.B220_crit_edge.us
  %lsr.iv21 = phi ptr [ %arg.data.4, %B56.endif.us.preheader ], [ %scevgep22, %B102.B220_crit_edge.us ]
  %lsr.iv = phi ptr [ %scevgep, %B56.endif.us.preheader ], [ %scevgep5, %B102.B220_crit_edge.us ]
  %.143202208.us = phi i64 [ %.150.us, %B102.B220_crit_edge.us ], [ 0, %B56.endif.us.preheader ]
  %2 = icmp ult i64 %arg.n, 4
  %.227.us = mul i64 %.143202208.us, %arg.data.5.1
  %.231.us = getelementptr double, ptr %arg.data.4, i64 %.227.us
  %.232.us = load double, ptr %.231.us, align 8
  br i1 %2, label %B102.B220_crit_edge.us.unr-lcssa, label %B106.us.preheader

B106.us.preheader:                                ; preds = %B56.endif.us
  br label %B106.us

B106.us:                                          ; preds = %B106.us.preheader, %B235.us.3
  %v.2.1193.us = phi double [ %v.3.2.us.3, %B235.us.3 ], [ 0.000000e+00, %B106.us.preheader ]
  %.325189191.us = phi i64 [ %.332.us.3, %B235.us.3 ], [ 0, %B106.us.preheader ]
  %3 = shl i64 %.325189191.us, 3
  %scevgep19 = getelementptr i8, ptr %lsr.iv, i64 %3
  %scevgep20 = getelementptr i8, ptr %scevgep19, i64 -536
  %.414.us = load double, ptr %scevgep20, align 8
  %.418.us = fsub double %.232.us, %.414.us
  %.423.us = fcmp olt double %.418.us, 0.000000e+00
  %.426.us = fcmp ogt double %.418.us, 9.000000e-04
  %or.cond.us = or i1 %.423.us, %.426.us
  br i1 %or.cond.us, label %B235.us, label %B164.us

B164.us:                                          ; preds = %B106.us
  %4 = shl i64 %.325189191.us, 3
  %scevgep17 = getelementptr i8, ptr %lsr.iv, i64 %4
  %scevgep18 = getelementptr i8, ptr %scevgep17, i64 -24
  %.495.us = load double, ptr %scevgep18, align 8
  %.499.us = fcmp ole double %.418.us, 3.000000e-04
  %"$phi208.4.2.3.us" = select i1 %.499.us, double 1.000000e+00, double 5.000000e-01
  %.521.us = fmul double %"$phi208.4.2.3.us", %.495.us
  %.527.us = fadd double %v.2.1193.us, %.521.us
  br label %B235.us

B235.us:                                          ; preds = %B164.us, %B106.us
  %v.3.2.us = phi double [ %.527.us, %B164.us ], [ %v.2.1193.us, %B106.us ]
  %5 = shl i64 %.325189191.us, 3
  %scevgep13 = getelementptr i8, ptr %lsr.iv, i64 %5
  %scevgep14 = getelementptr i8, ptr %scevgep13, i64 -528
  %.414.us.1 = load double, ptr %scevgep14, align 8
  %.418.us.1 = fsub double %.232.us, %.414.us.1
  %.423.us.1 = fcmp olt double %.418.us.1, 0.000000e+00
  %.426.us.1 = fcmp ogt double %.418.us.1, 9.000000e-04
  %or.cond.us.1 = or i1 %.423.us.1, %.426.us.1
  br i1 %or.cond.us.1, label %B235.us.1, label %B164.us.1

B164.us.1:                                        ; preds = %B235.us
  %6 = shl i64 %.325189191.us, 3
  %scevgep15 = getelementptr i8, ptr %lsr.iv, i64 %6
  %scevgep16 = getelementptr i8, ptr %scevgep15, i64 -16
  %.495.us.1 = load double, ptr %scevgep16, align 8
  %.499.us.1 = fcmp ole double %.418.us.1, 3.000000e-04
  %"$phi208.4.2.3.us.1" = select i1 %.499.us.1, double 1.000000e+00, double 5.000000e-01
  %.521.us.1 = fmul double %"$phi208.4.2.3.us.1", %.495.us.1
  %.527.us.1 = fadd double %v.3.2.us, %.521.us.1
  br label %B235.us.1

B235.us.1:                                        ; preds = %B164.us.1, %B235.us
  %v.3.2.us.1 = phi double [ %.527.us.1, %B164.us.1 ], [ %v.3.2.us, %B235.us ]
  %7 = shl i64 %.325189191.us, 3
  %scevgep9 = getelementptr i8, ptr %lsr.iv, i64 %7
  %scevgep10 = getelementptr i8, ptr %scevgep9, i64 -520
  %.414.us.2 = load double, ptr %scevgep10, align 8
  %.418.us.2 = fsub double %.232.us, %.414.us.2
  %.423.us.2 = fcmp olt double %.418.us.2, 0.000000e+00
  %.426.us.2 = fcmp ogt double %.418.us.2, 9.000000e-04
  %or.cond.us.2 = or i1 %.423.us.2, %.426.us.2
  br i1 %or.cond.us.2, label %B235.us.2, label %B164.us.2

B164.us.2:                                        ; preds = %B235.us.1
  %8 = shl i64 %.325189191.us, 3
  %scevgep11 = getelementptr i8, ptr %lsr.iv, i64 %8
  %scevgep12 = getelementptr i8, ptr %scevgep11, i64 -8
  %.495.us.2 = load double, ptr %scevgep12, align 8
  %.499.us.2 = fcmp ole double %.418.us.2, 3.000000e-04
  %"$phi208.4.2.3.us.2" = select i1 %.499.us.2, double 1.000000e+00, double 5.000000e-01
  %.521.us.2 = fmul double %"$phi208.4.2.3.us.2", %.495.us.2
  %.527.us.2 = fadd double %v.3.2.us.1, %.521.us.2
  br label %B235.us.2

B235.us.2:                                        ; preds = %B164.us.2, %B235.us.1
  %v.3.2.us.2 = phi double [ %.527.us.2, %B164.us.2 ], [ %v.3.2.us.1, %B235.us.1 ]
  %.332.us.3 = add nuw nsw i64 %.325189191.us, 4
  %9 = shl i64 %.325189191.us, 3
  %scevgep6 = getelementptr i8, ptr %lsr.iv, i64 %9
  %scevgep7 = getelementptr i8, ptr %scevgep6, i64 -512
  %.414.us.3 = load double, ptr %scevgep7, align 8
  %.418.us.3 = fsub double %.232.us, %.414.us.3
  %.423.us.3 = fcmp olt double %.418.us.3, 0.000000e+00
  %.426.us.3 = fcmp ogt double %.418.us.3, 9.000000e-04
  %or.cond.us.3 = or i1 %.423.us.3, %.426.us.3
  br i1 %or.cond.us.3, label %B235.us.3, label %B164.us.3

B164.us.3:                                        ; preds = %B235.us.2
  %10 = shl i64 %.325189191.us, 3
  %scevgep8 = getelementptr i8, ptr %lsr.iv, i64 %10
  %.495.us.3 = load double, ptr %scevgep8, align 8
  %.499.us.3 = fcmp ole double %.418.us.3, 3.000000e-04
  %"$phi208.4.2.3.us.3" = select i1 %.499.us.3, double 1.000000e+00, double 5.000000e-01
  %.521.us.3 = fmul double %"$phi208.4.2.3.us.3", %.495.us.3
  %.527.us.3 = fadd double %v.3.2.us.2, %.521.us.3
  br label %B235.us.3

B235.us.3:                                        ; preds = %B164.us.3, %B235.us.2
  %v.3.2.us.3 = phi double [ %.527.us.3, %B164.us.3 ], [ %v.3.2.us.2, %B235.us.2 ]
  %niter.ncmp.3 = icmp eq i64 %unroll_iter, %.332.us.3
  br i1 %niter.ncmp.3, label %B102.B220_crit_edge.us.unr-lcssa, label %B106.us

B102.B220_crit_edge.us.unr-lcssa:                 ; preds = %B235.us.3, %B56.endif.us
  %v.3.2.us.lcssa.ph = phi double [ poison, %B56.endif.us ], [ %v.3.2.us.3, %B235.us.3 ]
  %v.2.1193.us.unr = phi double [ 0.000000e+00, %B56.endif.us ], [ %v.3.2.us.3, %B235.us.3 ]
  %.325189191.us.unr = phi i64 [ 0, %B56.endif.us ], [ %.332.us.3, %B235.us.3 ]
  %11 = icmp eq i64 %xtraiter, 0
  br i1 %11, label %B102.B220_crit_edge.us, label %B106.us.epil.preheader

B106.us.epil.preheader:                           ; preds = %B102.B220_crit_edge.us.unr-lcssa
  %12 = shl i64 %.325189191.us.unr, 3
  %scevgep23 = getelementptr i8, ptr %lsr.iv21, i64 %12
  br label %B106.us.epil

B106.us.epil:                                     ; preds = %B106.us.epil.preheader, %B235.us.epil
  %v.2.1193.us.epil = phi double [ %v.3.2.us.epil, %B235.us.epil ], [ %v.2.1193.us.unr, %B106.us.epil.preheader ]
  %epil.iter = phi i64 [ %epil.iter.next, %B235.us.epil ], [ 0, %B106.us.epil.preheader ]
  %13 = shl nuw nsw i64 %epil.iter, 3
  %scevgep26 = getelementptr i8, ptr %scevgep23, i64 %13
  %scevgep27 = getelementptr i8, ptr %scevgep26, i64 8
  %.414.us.epil = load double, ptr %scevgep27, align 8
  %.418.us.epil = fsub double %.232.us, %.414.us.epil
  %.423.us.epil = fcmp olt double %.418.us.epil, 0.000000e+00
  %.426.us.epil = fcmp ogt double %.418.us.epil, 9.000000e-04
  %or.cond.us.epil = or i1 %.423.us.epil, %.426.us.epil
  br i1 %or.cond.us.epil, label %B235.us.epil, label %B164.us.epil

B164.us.epil:                                     ; preds = %B106.us.epil
  %14 = shl nuw nsw i64 %epil.iter, 3
  %scevgep24 = getelementptr i8, ptr %scevgep23, i64 %14
  %scevgep25 = getelementptr i8, ptr %scevgep24, i64 520
  %.495.us.epil = load double, ptr %scevgep25, align 8
  %.499.us.epil = fcmp ole double %.418.us.epil, 3.000000e-04
  %"$phi208.4.2.3.us.epil" = select i1 %.499.us.epil, double 1.000000e+00, double 5.000000e-01
  %.521.us.epil = fmul double %"$phi208.4.2.3.us.epil", %.495.us.epil
  %.527.us.epil = fadd double %v.2.1193.us.epil, %.521.us.epil
  br label %B235.us.epil

B235.us.epil:                                     ; preds = %B164.us.epil, %B106.us.epil
  %v.3.2.us.epil = phi double [ %.527.us.epil, %B164.us.epil ], [ %v.2.1193.us.epil, %B106.us.epil ]
  %epil.iter.next = add i64 %epil.iter, 1
  %epil.iter.cmp.not = icmp eq i64 %xtraiter, %epil.iter.next
  br i1 %epil.iter.cmp.not, label %B102.B220_crit_edge.us, label %B106.us.epil, !llvm.loop !0

B102.B220_crit_edge.us:                           ; preds = %B235.us.epil, %B102.B220_crit_edge.us.unr-lcssa
  %v.3.2.us.lcssa = phi double [ %v.3.2.us.lcssa.ph, %B102.B220_crit_edge.us.unr-lcssa ], [ %v.3.2.us.epil, %B235.us.epil ]
  %.150.us = add nuw nsw i64 %.143202208.us, 1
  %15 = getelementptr double, ptr %arg.out.4, i64 %.143202208.us
  store double %v.3.2.us.lcssa, ptr %15, align 8
  %scevgep5 = getelementptr i8, ptr %lsr.iv, i64 %0
  %scevgep22 = getelementptr i8, ptr %lsr.iv21, i64 %0
  %exitcond218.not = icmp eq i64 %.150.us, %arg.data.5.0
  br i1 %exitcond218.not, label %B234, label %B56.endif.us

B234:                                             ; preds = %B102.B220_crit_edge.us, %B56.endif.preheader, %B0.endif
  store ptr null, ptr %retptr, align 8
  ret i32 0
}

define noundef ptr @_ZN7cpython13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr nocapture readnone %py_closure, ptr %py_args, ptr nocapture readnone %py_kws) local_unnamed_addr {
entry:
  %.5 = alloca ptr, align 8
  %.6 = alloca ptr, align 8
  %.7 = alloca ptr, align 8
  %.8 = call i32 (ptr, ptr, i64, i64, ...) @PyArg_UnpackTuple(ptr %py_args, ptr nonnull @.const.scan, i64 3, i64 3, ptr nonnull %.5, ptr nonnull %.6, ptr nonnull %.7)
  %.9 = icmp eq i32 %.8, 0
  %.23 = alloca { ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] }, align 8
  %.64 = alloca { ptr, ptr, i64, i64, ptr, [1 x i64], [1 x i64] }, align 8
  %.86 = alloca ptr, align 8
  br i1 %.9, label %common.ret, label %entry.endif, !prof !2

common.ret:                                       ; preds = %arg0.err, %entry.endif.endif.endif, %entry, %entry.endif.endif.endif.endif.endif.endif.endif.endif, %entry.endif.if
  %common.ret.op = phi ptr [ null, %entry.endif.if ], [ @_Py_NoneStruct, %entry.endif.endif.endif.endif.endif.endif.endif.endif ], [ null, %entry ], [ null, %entry.endif.endif.endif ], [ null, %arg0.err ]
  ret ptr %common.ret.op

entry.endif:                                      ; preds = %entry
  %.13 = load ptr, ptr @_ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE, align 8
  %.18 = icmp eq ptr %.13, null
  br i1 %.18, label %entry.endif.if, label %entry.endif.endif, !prof !2

entry.endif.if:                                   ; preds = %entry.endif
  call void @PyErr_SetString(ptr nonnull @PyExc_RuntimeError, ptr nonnull @".const.missing Environment: _ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE")
  br label %common.ret

entry.endif.endif:                                ; preds = %entry.endif
  %.22 = load ptr, ptr %.5, align 8
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(72) %.23, i8 0, i64 72, i1 false)
  %.27 = call i32 @NRT_adapt_ndarray_from_python(ptr %.22, ptr nonnull %.23)
  %sunkaddr = getelementptr inbounds i8, ptr %.23, i64 24
  %.31 = load i64, ptr %sunkaddr, align 8
  %.32 = icmp ne i64 %.31, 8
  %.33 = icmp ne i32 %.27, 0
  %.34 = or i1 %.33, %.32
  br i1 %.34, label %entry.endif.endif.if, label %entry.endif.endif.endif, !prof !2

entry.endif.endif.if:                             ; preds = %entry.endif.endif
  call void @PyErr_SetString(ptr nonnull @PyExc_TypeError, ptr nonnull @".const.can't unbox array from PyObject into native value.  The object maybe of a different type")
  br label %entry.endif.endif.endif

entry.endif.endif.endif:                          ; preds = %entry.endif.endif.if, %entry.endif.endif
  %.38.fca.0.load = load ptr, ptr %.23, align 8
  %sunkaddr1 = getelementptr inbounds i8, ptr %.23, i64 32
  %.38.fca.4.load = load ptr, ptr %sunkaddr1, align 8
  %sunkaddr2 = getelementptr inbounds i8, ptr %.23, i64 40
  %.38.fca.5.0.load = load i64, ptr %sunkaddr2, align 8
  %sunkaddr3 = getelementptr inbounds i8, ptr %.23, i64 48
  %.38.fca.5.1.load = load i64, ptr %sunkaddr3, align 8
  br i1 %.34, label %common.ret, label %entry.endif.endif.endif.endif, !prof !2

entry.endif.endif.endif.endif:                    ; preds = %entry.endif.endif.endif
  %.47 = load ptr, ptr %.6, align 8
  %.50 = call ptr @PyNumber_Long(ptr %.47)
  %.51.not = icmp eq ptr %.50, null
  br i1 %.51.not, label %entry.endif.endif.endif.endif.endif, label %entry.endif.endif.endif.endif.if, !prof !2

arg0.err:                                         ; preds = %entry.endif.endif.endif.endif.endif.endif.if, %entry.endif.endif.endif.endif.endif
  call void @NRT_decref(ptr %.38.fca.0.load)
  br label %common.ret

entry.endif.endif.endif.endif.if:                 ; preds = %entry.endif.endif.endif.endif
  %.53 = call i64 @PyLong_AsLongLong(ptr nonnull %.50)
  call void @Py_DecRef(ptr nonnull %.50)
  br label %entry.endif.endif.endif.endif.endif

entry.endif.endif.endif.endif.endif:              ; preds = %entry.endif.endif.endif.endif.if, %entry.endif.endif.endif.endif
  %.48.0 = phi i64 [ %.53, %entry.endif.endif.endif.endif.if ], [ 0, %entry.endif.endif.endif.endif ]
  %.58 = call ptr @PyErr_Occurred()
  %.59.not = icmp eq ptr %.58, null
  br i1 %.59.not, label %entry.endif.endif.endif.endif.endif.endif, label %arg0.err, !prof !3

entry.endif.endif.endif.endif.endif.endif:        ; preds = %entry.endif.endif.endif.endif.endif
  %.63 = load ptr, ptr %.7, align 8
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(56) %.64, i8 0, i64 56, i1 false)
  %.68 = call i32 @NRT_adapt_ndarray_from_python(ptr %.63, ptr nonnull %.64)
  %sunkaddr4 = getelementptr inbounds i8, ptr %.64, i64 24
  %.72 = load i64, ptr %sunkaddr4, align 8
  %.73 = icmp ne i64 %.72, 8
  %.74 = icmp ne i32 %.68, 0
  %.75 = or i1 %.74, %.73
  br i1 %.75, label %entry.endif.endif.endif.endif.endif.endif.if, label %entry.endif.endif.endif.endif.endif.endif.endif.endif, !prof !2

entry.endif.endif.endif.endif.endif.endif.if:     ; preds = %entry.endif.endif.endif.endif.endif.endif
  call void @PyErr_SetString(ptr nonnull @PyExc_TypeError, ptr nonnull @".const.can't unbox array from PyObject into native value.  The object maybe of a different type")
  br label %arg0.err

entry.endif.endif.endif.endif.endif.endif.endif.endif: ; preds = %entry.endif.endif.endif.endif.endif.endif
  %.79.fca.0.load = load ptr, ptr %.64, align 8
  %sunkaddr5 = getelementptr inbounds i8, ptr %.64, i64 32
  %.79.fca.4.load = load ptr, ptr %sunkaddr5, align 8
  %.96 = call i32 @_ZN13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr nonnull %.86, ptr nonnull poison, ptr poison, ptr poison, i64 poison, i64 poison, ptr %.38.fca.4.load, i64 %.38.fca.5.0.load, i64 %.38.fca.5.1.load, i64 poison, i64 poison, i64 %.48.0, ptr poison, ptr poison, i64 poison, i64 poison, ptr %.79.fca.4.load, i64 poison, i64 poison) #3
  call void @NRT_decref(ptr %.38.fca.0.load)
  call void @NRT_decref(ptr %.79.fca.0.load)
  call void @Py_IncRef(ptr nonnull @_Py_NoneStruct)
  br label %common.ret
}

declare i32 @PyArg_UnpackTuple(ptr, ptr, i64, i64, ...) local_unnamed_addr

declare void @PyErr_SetString(ptr, ptr) local_unnamed_addr

; Function Attrs: mustprogress nocallback nofree nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr nocapture writeonly, i8, i64, i1 immarg) #1

declare i32 @NRT_adapt_ndarray_from_python(ptr nocapture, ptr nocapture) local_unnamed_addr

declare ptr @PyNumber_Long(ptr) local_unnamed_addr

declare i64 @PyLong_AsLongLong(ptr) local_unnamed_addr

declare void @Py_DecRef(ptr) local_unnamed_addr

declare ptr @PyErr_Occurred() local_unnamed_addr

declare void @Py_IncRef(ptr) local_unnamed_addr

; Function Attrs: nofree norecurse nosync nounwind memory(readwrite, inaccessiblemem: none)
define ptr @cfunc._ZN13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE({ ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] } %.1, i64 %.2, { ptr, ptr, i64, i64, ptr, [1 x i64], [1 x i64] } %.3) local_unnamed_addr #2 {
entry:
  %.5 = alloca ptr, align 8
  store ptr null, ptr %.5, align 8
  %extracted.data = extractvalue { ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] } %.1, 4
  %extracted.shape = extractvalue { ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] } %.1, 5
  %.9 = extractvalue [2 x i64] %extracted.shape, 0
  %.10 = extractvalue [2 x i64] %extracted.shape, 1
  %extracted.data.1 = extractvalue { ptr, ptr, i64, i64, ptr, [1 x i64], [1 x i64] } %.3, 4
  %.15 = call i32 @_ZN13_3cdynamic_3e4scanB2v1B38c8tJTIeFIjxB2IKSgI4CrvQClQZ6FczSBAA_3dE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr nonnull %.5, ptr nonnull poison, ptr poison, ptr poison, i64 poison, i64 poison, ptr %extracted.data, i64 %.9, i64 %.10, i64 poison, i64 poison, i64 %.2, ptr poison, ptr poison, i64 poison, i64 poison, ptr %extracted.data.1, i64 poison, i64 poison) #3
  %.25 = load ptr, ptr %.5, align 8
  ret ptr %.25
}

; Function Attrs: noinline
define linkonce_odr void @NRT_decref(ptr %.1) local_unnamed_addr #3 {
.3:
  %.4 = icmp eq ptr %.1, null
  br i1 %.4, label %common.ret1, label %.3.endif, !prof !2

common.ret1:                                      ; preds = %.3, %.3.endif
  ret void

.3.endif:                                         ; preds = %.3
  fence release
  %0 = tail call i8 @llvm.x86.atomic.sub.cc.i64(ptr nonnull %.1, i64 1, i32 4)
  %1 = trunc i8 %0 to i1
  br i1 %1, label %.3.endif.if, label %common.ret1, !prof !2

.3.endif.if:                                      ; preds = %.3.endif
  fence acquire
  tail call void @NRT_MemInfo_call_dtor(ptr nonnull %.1)
  ret void
}

; Function Attrs: nounwind
declare i8 @llvm.x86.atomic.sub.cc.i64(ptr, i64, i32 immarg) #4

declare void @NRT_MemInfo_call_dtor(ptr) local_unnamed_addr

attributes #0 = { nofree norecurse nosync nounwind memory(argmem: readwrite) }
attributes #1 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #2 = { nofree norecurse nosync nounwind memory(readwrite, inaccessiblemem: none) }
attributes #3 = { noinline }
attributes #4 = { nounwind }

!0 = distinct !{!0, !1}
!1 = !{!"llvm.loop.unroll.disable"}
!2 = !{!"branch_weights", i32 1, i32 99}
!3 = !{!"branch_weights", i32 99, i32 1}

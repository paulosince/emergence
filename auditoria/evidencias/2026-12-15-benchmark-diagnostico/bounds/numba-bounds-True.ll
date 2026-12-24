; ModuleID = 'scan'
source_filename = "<string>"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@.const.pickledata.139985908261632 = internal constant [68 x i8] c"\80\04\959\00\00\00\00\00\00\00\8C\08builtins\94\8C\0AIndexError\94\93\94\8C\16index is out of bounds\94\85\94N\87\94."
@.const.pickledata.139985908261632.sha1 = internal constant [20 x i8] c"\E2\11\EEH]\FD\D7p\89\13Jm7\84)\0E\D4\12\DD\CC"
@.const.picklebuf.139985908261632 = internal constant { ptr, i32, ptr, ptr, i32 } { ptr @.const.pickledata.139985908261632, i32 68, ptr @.const.pickledata.139985908261632.sha1, ptr null, i32 0 }
@.const.scan = internal constant [5 x i8] c"scan\00"
@_ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE = common local_unnamed_addr global ptr null
@".const.missing Environment: _ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE" = internal constant [168 x i8] c"missing Environment: _ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE\00"
@PyExc_TypeError = external global i8
@".const.can't unbox array from PyObject into native value.  The object maybe of a different type" = internal constant [89 x i8] c"can't unbox array from PyObject into native value.  The object maybe of a different type\00"
@_Py_NoneStruct = external global i8
@".const.Error creating Python tuple from runtime exception arguments" = internal constant [61 x i8] c"Error creating Python tuple from runtime exception arguments\00"
@PyExc_RuntimeError = external global i8
@".const.Error creating Python tuple from runtime exception arguments.1" = internal constant [61 x i8] c"Error creating Python tuple from runtime exception arguments\00"
@".const.<numba.core.cpu.CPUContext object at 0x7f510255ad50>" = internal constant [53 x i8] c"<numba.core.cpu.CPUContext object at 0x7f510255ad50>\00"

; Function Attrs: nofree norecurse nosync nounwind memory(argmem: readwrite)
define range(i32 0, 2) i32 @_ZN13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr noalias nocapture writeonly %retptr, ptr noalias nocapture writeonly %excinfo, ptr nocapture readnone %arg.data.0, ptr nocapture readnone %arg.data.1, i64 %arg.data.2, i64 %arg.data.3, ptr nocapture readonly %arg.data.4, i64 %arg.data.5.0, i64 %arg.data.5.1, i64 %arg.data.6.0, i64 %arg.data.6.1, i64 %arg.n, ptr nocapture readnone %arg.out.0, ptr nocapture readnone %arg.out.1, i64 %arg.out.2, i64 %arg.out.3, ptr nocapture writeonly %arg.out.4, i64 %arg.out.5.0, i64 %arg.out.6.0) local_unnamed_addr #0 {
B0.endif:
  %arg.n.fr = freeze i64 %arg.n
  %arg.data.5.1.fr = freeze i64 %arg.data.5.1
  %.137253.not = icmp slt i64 %arg.data.5.0, 1
  br i1 %.137253.not, label %B234, label %B56.lr.ph

B56.lr.ph:                                        ; preds = %B0.endif
  %.225 = icmp slt i64 %arg.data.5.1.fr, 1
  br i1 %.225, label %B56.endif.endif.if, label %B56.lr.ph.split, !prof !0

B56.lr.ph.split:                                  ; preds = %B56.lr.ph
  %.347214 = icmp sgt i64 %arg.n.fr, 0
  br i1 %.347214, label %B56.us273.preheader, label %B56.preheader

B56.preheader:                                    ; preds = %B56.lr.ph.split
  %smax = tail call i64 @llvm.smax.i64(i64 %arg.out.5.0, i64 0)
  %0 = add nsw i64 %arg.data.5.0, -1
  %umin = tail call i64 @llvm.umin.i64(i64 %smax, i64 %0)
  %1 = freeze i64 %umin
  %umin21 = tail call i64 @llvm.umin.i64(i64 %1, i64 %arg.data.5.0)
  %min.iters.check = icmp ult i64 %umin21, 16
  br i1 %min.iters.check, label %B56.preheader22, label %vector.ph

B56.preheader22:                                  ; preds = %vector.body, %B56.preheader
  %.143229256.ph = phi i64 [ 0, %B56.preheader ], [ %n.vec, %vector.body ]
  br label %B56

vector.ph:                                        ; preds = %B56.preheader
  %2 = add nuw i64 %umin21, 1
  %n.mod.vf = and i64 %2, 15
  %3 = icmp eq i64 %n.mod.vf, 0
  %4 = select i1 %3, i64 16, i64 %n.mod.vf
  %n.vec = sub i64 %2, %4
  br label %vector.body

vector.body:                                      ; preds = %vector.body, %vector.ph
  %index = phi i64 [ 0, %vector.ph ], [ %index.next, %vector.body ]
  %sunkaddr = mul i64 %index, 8
  %sunkaddr42 = getelementptr i8, ptr %arg.out.4, i64 %sunkaddr
  store <4 x double> zeroinitializer, ptr %sunkaddr42, align 8
  %sunkaddr43 = mul i64 %index, 8
  %sunkaddr44 = getelementptr i8, ptr %arg.out.4, i64 %sunkaddr43
  %sunkaddr45 = getelementptr i8, ptr %sunkaddr44, i64 32
  store <4 x double> zeroinitializer, ptr %sunkaddr45, align 8
  %sunkaddr46 = mul i64 %index, 8
  %sunkaddr47 = getelementptr i8, ptr %arg.out.4, i64 %sunkaddr46
  %sunkaddr48 = getelementptr i8, ptr %sunkaddr47, i64 64
  store <4 x double> zeroinitializer, ptr %sunkaddr48, align 8
  %sunkaddr49 = mul i64 %index, 8
  %sunkaddr50 = getelementptr i8, ptr %arg.out.4, i64 %sunkaddr49
  %sunkaddr51 = getelementptr i8, ptr %sunkaddr50, i64 96
  store <4 x double> zeroinitializer, ptr %sunkaddr51, align 8
  %index.next = add nuw i64 %index, 16
  %5 = icmp eq i64 %n.vec, %index.next
  br i1 %5, label %B56.preheader22, label %vector.body, !llvm.loop !1

B56.us273.preheader:                              ; preds = %B56.lr.ph.split
  %smax12 = tail call i64 @llvm.smax.i64(i64 %arg.out.5.0, i64 0)
  %6 = shl i64 %arg.data.5.1.fr, 3
  %7 = sub i64 1, %arg.data.5.1.fr
  %8 = sub i64 0, %arg.n.fr
  br label %B56.us273

B56.us273:                                        ; preds = %B56.us273.preheader, %B220.endif.endif.us
  %lsr.iv = phi ptr [ %arg.data.4, %B56.us273.preheader ], [ %scevgep, %B220.endif.endif.us ]
  %.143229256.us275 = phi i64 [ %.150.us279, %B220.endif.endif.us ], [ 0, %B56.us273.preheader ]
  %.150.us279 = add nuw nsw i64 %.143229256.us275, 1
  %exitcond11.not = icmp eq i64 %.143229256.us275, %arg.data.5.0
  br i1 %exitcond11.not, label %B56.if, label %B56.endif.endif.us286, !prof !0

B56.endif.endif.us286:                            ; preds = %B56.us273
  %.255.us = mul i64 %.143229256.us275, %arg.data.5.1.fr
  %.259.us = getelementptr double, ptr %arg.data.4, i64 %.255.us
  %.260.us = load double, ptr %.259.us, align 8
  br label %B106.endif.endif.us

B220.endif.endif.us:                              ; preds = %B102.B220_crit_edge.us
  %.667.us = getelementptr double, ptr %arg.out.4, i64 %.143229256.us275
  store double %v.3.2.us, ptr %.667.us, align 8
  %scevgep = getelementptr i8, ptr %lsr.iv, i64 %6
  %exitcond342.not = icmp eq i64 %arg.data.5.0, %.150.us279
  br i1 %exitcond342.not, label %B234, label %B56.us273

B106.endif.endif.us:                              ; preds = %B56.endif.endif.us286, %B235.us
  %lsr.iv29 = phi i64 [ 65, %B56.endif.endif.us286 ], [ %lsr.iv.next, %B235.us ]
  %v.2.1217.us = phi double [ 0.000000e+00, %B56.endif.endif.us286 ], [ %v.3.2.us, %B235.us ]
  %9 = add i64 %7, %lsr.iv29
  %exitcond340.not = icmp eq i64 %9, 65
  br i1 %exitcond340.not, label %B106.endif.endif.if, label %B106.endif.endif.endif.endif.us, !prof !0

B106.endif.endif.endif.endif.us:                  ; preds = %B106.endif.endif.us
  %10 = shl i64 %lsr.iv29, 3
  %scevgep31 = getelementptr i8, ptr %lsr.iv, i64 %10
  %scevgep32 = getelementptr i8, ptr %scevgep31, i64 -512
  %.470.us = load double, ptr %scevgep32, align 8
  %.474.us = fsub double %.260.us, %.470.us
  %.479.us = fcmp olt double %.474.us, 0.000000e+00
  %.482.us = fcmp ogt double %.474.us, 9.000000e-04
  %or.cond.us = or i1 %.479.us, %.482.us
  br i1 %or.cond.us, label %B235.us, label %B164.endif.endif.us

B164.endif.endif.us:                              ; preds = %B106.endif.endif.endif.endif.us
  %.544.not.us = icmp slt i64 %lsr.iv29, %arg.data.5.1.fr
  br i1 %.544.not.us, label %B164.endif.endif.endif.endif.us, label %B164.endif.endif.if, !prof !4

B164.endif.endif.endif.endif.us:                  ; preds = %B164.endif.endif.us
  %11 = shl i64 %lsr.iv29, 3
  %scevgep30 = getelementptr i8, ptr %lsr.iv, i64 %11
  %.579.us = load double, ptr %scevgep30, align 8
  %.583.us = fcmp ole double %.474.us, 3.000000e-04
  %"$phi208.4.2.3.us" = select i1 %.583.us, double 1.000000e+00, double 5.000000e-01
  %.605.us = fmul double %"$phi208.4.2.3.us", %.579.us
  %.611.us = fadd double %v.2.1217.us, %.605.us
  br label %B235.us

B235.us:                                          ; preds = %B164.endif.endif.endif.endif.us, %B106.endif.endif.endif.endif.us
  %v.3.2.us = phi double [ %.611.us, %B164.endif.endif.endif.endif.us ], [ %v.2.1217.us, %B106.endif.endif.endif.endif.us ]
  %lsr.iv.next = add nuw i64 %lsr.iv29, 1
  %12 = add i64 %8, %lsr.iv.next
  %exitcond341.not = icmp eq i64 %12, 65
  br i1 %exitcond341.not, label %B102.B220_crit_edge.us, label %B106.endif.endif.us

B102.B220_crit_edge.us:                           ; preds = %B235.us
  %exitcond13.not = icmp eq i64 %.143229256.us275, %smax12
  br i1 %exitcond13.not, label %B220.if, label %B220.endif.endif.us, !prof !0

B56:                                              ; preds = %B56.preheader22, %B220.endif.endif
  %.143229256 = phi i64 [ %.150, %B220.endif.endif ], [ %.143229256.ph, %B56.preheader22 ]
  %.150 = add i64 %.143229256, 1
  %exitcond.not14 = icmp eq i64 %arg.data.5.0, %.143229256
  br i1 %exitcond.not14, label %B56.if, label %B56.endif.endif, !prof !0

common.ret:                                       ; preds = %B220.if, %B164.endif.endif.if, %B106.endif.endif.if, %B56.endif.endif.if, %B56.if, %B234
  %common.ret.op = phi i32 [ 0, %B234 ], [ 1, %B56.if ], [ 1, %B56.endif.endif.if ], [ 1, %B106.endif.endif.if ], [ 1, %B164.endif.endif.if ], [ 1, %B220.if ]
  ret i32 %common.ret.op

B234:                                             ; preds = %B220.endif.endif, %B220.endif.endif.us, %B0.endif
  store ptr null, ptr %retptr, align 8
  br label %common.ret

B56.if:                                           ; preds = %B56, %B56.us273
  store ptr @.const.picklebuf.139985908261632, ptr %excinfo, align 8, !numba_exception_output !5
  br label %common.ret

B56.endif.endif:                                  ; preds = %B56
  %exitcond10.not = icmp eq i64 %smax, %.143229256
  br i1 %exitcond10.not, label %B220.if, label %B220.endif.endif, !prof !0

B56.endif.endif.if:                               ; preds = %B56.lr.ph
  store ptr @.const.picklebuf.139985908261632, ptr %excinfo, align 8, !numba_exception_output !5
  br label %common.ret

B106.endif.endif.if:                              ; preds = %B106.endif.endif.us
  store ptr @.const.picklebuf.139985908261632, ptr %excinfo, align 8, !numba_exception_output !5
  br label %common.ret

B164.endif.endif.if:                              ; preds = %B164.endif.endif.us
  store ptr @.const.picklebuf.139985908261632, ptr %excinfo, align 8, !numba_exception_output !5
  br label %common.ret

B220.if:                                          ; preds = %B56.endif.endif, %B102.B220_crit_edge.us
  store ptr @.const.picklebuf.139985908261632, ptr %excinfo, align 8, !numba_exception_output !5
  br label %common.ret

B220.endif.endif:                                 ; preds = %B56.endif.endif
  %13 = shl i64 %.143229256, 3
  %scevgep33 = getelementptr i8, ptr %arg.out.4, i64 %13
  store double 0.000000e+00, ptr %scevgep33, align 8
  %exitcond.not = icmp eq i64 %arg.data.5.0, %.150
  br i1 %exitcond.not, label %B234, label %B56, !llvm.loop !6
}

define noundef ptr @_ZN7cpython13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr nocapture readnone %py_closure, ptr %py_args, ptr nocapture readnone %py_kws) local_unnamed_addr {
entry:
  %.5 = alloca ptr, align 8
  %.6 = alloca ptr, align 8
  %.7 = alloca ptr, align 8
  %.8 = call i32 (ptr, ptr, i64, i64, ...) @PyArg_UnpackTuple(ptr %py_args, ptr nonnull @.const.scan, i64 3, i64 3, ptr nonnull %.5, ptr nonnull %.6, ptr nonnull %.7)
  %.9 = icmp eq i32 %.8, 0
  %.23 = alloca { ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] }, align 8
  %.64 = alloca { ptr, ptr, i64, i64, ptr, [1 x i64], [1 x i64] }, align 8
  %.86 = alloca ptr, align 8
  %excinfo = alloca ptr, align 8
  store ptr null, ptr %excinfo, align 8
  br i1 %.9, label %common.ret, label %entry.endif, !prof !0

common.ret:                                       ; preds = %entry.endif.endif.endif.e...endif.if.endif.if, %entry.endif.endif.endif.e...endif.if.endif, %arg0.err, %entry.endif.endif.endif, %entry, %entry.endif.endif.endif.e...endif.if.if.if, %entry.endif.endif.endif.e...if.endif, %entry.endif.if
  %common.ret.op = phi ptr [ null, %entry.endif.if ], [ @_Py_NoneStruct, %entry.endif.endif.endif.e...if.endif ], [ null, %entry.endif.endif.endif.e...endif.if.if.if ], [ null, %entry ], [ null, %entry.endif.endif.endif ], [ null, %arg0.err ], [ null, %entry.endif.endif.endif.e...endif.if.endif ], [ null, %entry.endif.endif.endif.e...endif.if.endif.if ]
  ret ptr %common.ret.op

entry.endif:                                      ; preds = %entry
  %.13 = load ptr, ptr @_ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE, align 8
  %.18 = icmp eq ptr %.13, null
  br i1 %.18, label %entry.endif.if, label %entry.endif.endif, !prof !0

entry.endif.if:                                   ; preds = %entry.endif
  call void @PyErr_SetString(ptr nonnull @PyExc_RuntimeError, ptr nonnull @".const.missing Environment: _ZN08NumbaEnv13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE")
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
  br i1 %.34, label %entry.endif.endif.if, label %entry.endif.endif.endif, !prof !0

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
  br i1 %.34, label %common.ret, label %entry.endif.endif.endif.endif, !prof !0

entry.endif.endif.endif.endif:                    ; preds = %entry.endif.endif.endif
  %.47 = load ptr, ptr %.6, align 8
  %.50 = call ptr @PyNumber_Long(ptr %.47)
  %.51.not = icmp eq ptr %.50, null
  br i1 %.51.not, label %entry.endif.endif.endif.endif.endif, label %entry.endif.endif.endif.endif.if, !prof !0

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
  br i1 %.59.not, label %entry.endif.endif.endif.endif.endif.endif, label %arg0.err, !prof !4

entry.endif.endif.endif.endif.endif.endif:        ; preds = %entry.endif.endif.endif.endif.endif
  %.63 = load ptr, ptr %.7, align 8
  call void @llvm.memset.p0.i64(ptr noundef nonnull align 8 dereferenceable(56) %.64, i8 0, i64 56, i1 false)
  %.68 = call i32 @NRT_adapt_ndarray_from_python(ptr %.63, ptr nonnull %.64)
  %sunkaddr4 = getelementptr inbounds i8, ptr %.64, i64 24
  %.72 = load i64, ptr %sunkaddr4, align 8
  %.73 = icmp ne i64 %.72, 8
  %.74 = icmp ne i32 %.68, 0
  %.75 = or i1 %.74, %.73
  br i1 %.75, label %entry.endif.endif.endif.endif.endif.endif.if, label %entry.endif.endif.endif.endif.endif.endif.endif.endif, !prof !0

entry.endif.endif.endif.endif.endif.endif.if:     ; preds = %entry.endif.endif.endif.endif.endif.endif
  call void @PyErr_SetString(ptr nonnull @PyExc_TypeError, ptr nonnull @".const.can't unbox array from PyObject into native value.  The object maybe of a different type")
  br label %arg0.err

entry.endif.endif.endif.endif.endif.endif.endif.endif: ; preds = %entry.endif.endif.endif.endif.endif.endif
  %.79.fca.0.load = load ptr, ptr %.64, align 8
  %sunkaddr5 = getelementptr inbounds i8, ptr %.64, i64 32
  %.79.fca.4.load = load ptr, ptr %sunkaddr5, align 8
  %sunkaddr6 = getelementptr inbounds i8, ptr %.64, i64 40
  %.79.fca.5.0.load = load i64, ptr %sunkaddr6, align 8
  store ptr null, ptr %.86, align 8
  %.96 = call i32 @_ZN13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr nonnull %.86, ptr nonnull %excinfo, ptr poison, ptr poison, i64 poison, i64 poison, ptr %.38.fca.4.load, i64 %.38.fca.5.0.load, i64 %.38.fca.5.1.load, i64 poison, i64 poison, i64 %.48.0, ptr poison, ptr poison, i64 poison, i64 poison, ptr %.79.fca.4.load, i64 %.79.fca.5.0.load, i64 poison) #2
  %.97 = load ptr, ptr %excinfo, align 8
  call void @NRT_decref(ptr %.38.fca.0.load)
  call void @NRT_decref(ptr %.79.fca.0.load)
  %cond = icmp eq i32 %.96, 0
  br i1 %cond, label %entry.endif.endif.endif.e...if.endif, label %entry.endif.endif.endif.e...endif.if

entry.endif.endif.endif.e...if.endif:             ; preds = %entry.endif.endif.endif.endif.endif.endif.endif.endif
  call void @Py_IncRef(ptr nonnull @_Py_NoneStruct)
  br label %common.ret

entry.endif.endif.endif.e...endif.if:             ; preds = %entry.endif.endif.endif.endif.endif.endif.endif.endif
  call void @PyErr_Clear()
  %.124 = load { ptr, i32, ptr, ptr, i32 }, ptr %.97, align 8
  %.125 = extractvalue { ptr, i32, ptr, ptr, i32 } %.124, 4
  %.126 = icmp sgt i32 %.125, 0
  %.129 = extractvalue { ptr, i32, ptr, ptr, i32 } %.124, 0
  %.131 = extractvalue { ptr, i32, ptr, ptr, i32 } %.124, 1
  br i1 %.126, label %entry.endif.endif.endif.e...endif.if.if, label %entry.endif.endif.endif.e...endif.if.else

entry.endif.endif.endif.e...endif.if.if:          ; preds = %entry.endif.endif.endif.e...endif.if
  %.132 = sext i32 %.131 to i64
  %.133 = call ptr @PyBytes_FromStringAndSize(ptr %.129, i64 %.132)
  %.134 = load { ptr, i32, ptr, ptr, i32 }, ptr %.97, align 8
  %.135 = extractvalue { ptr, i32, ptr, ptr, i32 } %.134, 2
  %.137 = extractvalue { ptr, i32, ptr, ptr, i32 } %.134, 3
  %.139 = call ptr %.137(ptr %.135)
  %.140 = icmp eq ptr %.139, null
  br i1 %.140, label %entry.endif.endif.endif.e...endif.if.if.if, label %entry.endif.endif.endif.e...endif.if.if.endif, !prof !0

entry.endif.endif.endif.e...endif.if.else:        ; preds = %entry.endif.endif.endif.e...endif.if
  %.153 = extractvalue { ptr, i32, ptr, ptr, i32 } %.124, 2
  %.154 = call ptr @numba_unpickle(ptr %.129, i32 %.131, ptr %.153)
  br label %entry.endif.endif.endif.e...endif.if.endif

entry.endif.endif.endif.e...endif.if.endif:       ; preds = %entry.endif.endif.endif.e...endif.if.if.endif, %entry.endif.endif.endif.e...endif.if.else
  %.156 = phi ptr [ %.144, %entry.endif.endif.endif.e...endif.if.if.endif ], [ %.154, %entry.endif.endif.endif.e...endif.if.else ]
  %.157.not = icmp eq ptr %.156, null
  br i1 %.157.not, label %common.ret, label %entry.endif.endif.endif.e...endif.if.endif.if, !prof !0

entry.endif.endif.endif.e...endif.if.if.if:       ; preds = %entry.endif.endif.endif.e...endif.if.if
  call void @PyErr_SetString(ptr nonnull @PyExc_RuntimeError, ptr nonnull @".const.Error creating Python tuple from runtime exception arguments")
  br label %common.ret

entry.endif.endif.endif.e...endif.if.if.endif:    ; preds = %entry.endif.endif.endif.e...endif.if.if
  %.144 = call ptr @numba_runtime_build_excinfo_struct(ptr %.133, ptr nonnull %.139)
  call void @NRT_Free(ptr nonnull %.97)
  br label %entry.endif.endif.endif.e...endif.if.endif

entry.endif.endif.endif.e...endif.if.endif.if:    ; preds = %entry.endif.endif.endif.e...endif.if.endif
  call void @numba_do_raise(ptr nonnull %.156)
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

declare void @PyErr_Clear() local_unnamed_addr

declare ptr @PyBytes_FromStringAndSize(ptr, i64) local_unnamed_addr

declare ptr @numba_unpickle(ptr, i32, ptr) local_unnamed_addr

declare ptr @numba_runtime_build_excinfo_struct(ptr, ptr) local_unnamed_addr

declare void @NRT_Free(ptr) local_unnamed_addr

declare void @numba_do_raise(ptr) local_unnamed_addr

define ptr @cfunc._ZN13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE({ ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] } %.1, i64 %.2, { ptr, ptr, i64, i64, ptr, [1 x i64], [1 x i64] } %.3) local_unnamed_addr {
entry:
  %.5 = alloca ptr, align 8
  store ptr null, ptr %.5, align 8
  %excinfo = alloca ptr, align 8
  store ptr null, ptr %excinfo, align 8
  %extracted.data = extractvalue { ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] } %.1, 4
  %extracted.shape = extractvalue { ptr, ptr, i64, i64, ptr, [2 x i64], [2 x i64] } %.1, 5
  %.9 = extractvalue [2 x i64] %extracted.shape, 0
  %.10 = extractvalue [2 x i64] %extracted.shape, 1
  %extracted.data.1 = extractvalue { ptr, ptr, i64, i64, ptr, [1 x i64], [1 x i64] } %.3, 4
  %extracted.shape.1 = extractvalue { ptr, ptr, i64, i64, ptr, [1 x i64], [1 x i64] } %.3, 5
  %.13 = extractvalue [1 x i64] %extracted.shape.1, 0
  %.15 = call i32 @_ZN13_3cdynamic_3e4scanB2v1B42c8tJTC_2fWQIouW1D06yigpSlUUYwUBJUGeh7M0gQAE5ArrayIdLi2E1C7mutable7alignedEx5ArrayIdLi1E1C7mutable7alignedE(ptr nonnull %.5, ptr nonnull %excinfo, ptr poison, ptr poison, i64 poison, i64 poison, ptr %extracted.data, i64 %.9, i64 %.10, i64 poison, i64 poison, i64 %.2, ptr poison, ptr poison, i64 poison, i64 poison, ptr %extracted.data.1, i64 %.13, i64 poison) #2
  %.16 = load ptr, ptr %excinfo, align 8
  %.25 = load ptr, ptr %.5, align 8
  %.27 = alloca i32, align 4
  store i32 0, ptr %.27, align 4
  %cond = icmp eq i32 %.15, 0
  br i1 %cond, label %common.ret, label %entry.if.if

common.ret:                                       ; preds = %entry, %.30, %entry.if.if.if.if
  %common.ret.op = phi ptr [ null, %entry.if.if.if.if ], [ %.25, %.30 ], [ %.25, %entry ]
  ret ptr %common.ret.op

.30:                                              ; preds = %entry.if.if.endif, %entry.if.if.endif.if
  %.78 = call ptr @PyUnicode_FromString(ptr nonnull @".const.<numba.core.cpu.CPUContext object at 0x7f510255ad50>")
  call void @PyErr_WriteUnraisable(ptr %.78)
  call void @Py_DecRef(ptr %.78)
  call void @numba_gil_release(ptr nonnull %.27)
  br label %common.ret

entry.if.if:                                      ; preds = %entry
  call void @numba_gil_ensure(ptr nonnull %.27)
  call void @PyErr_Clear()
  %.33 = load { ptr, i32, ptr, ptr, i32 }, ptr %.16, align 8
  %.34 = extractvalue { ptr, i32, ptr, ptr, i32 } %.33, 4
  %.35 = icmp sgt i32 %.34, 0
  %.38 = extractvalue { ptr, i32, ptr, ptr, i32 } %.33, 0
  %.40 = extractvalue { ptr, i32, ptr, ptr, i32 } %.33, 1
  br i1 %.35, label %entry.if.if.if, label %entry.if.if.else

entry.if.if.if:                                   ; preds = %entry.if.if
  %.41 = sext i32 %.40 to i64
  %.42 = call ptr @PyBytes_FromStringAndSize(ptr %.38, i64 %.41)
  %.43 = load { ptr, i32, ptr, ptr, i32 }, ptr %.16, align 8
  %.44 = extractvalue { ptr, i32, ptr, ptr, i32 } %.43, 2
  %.46 = extractvalue { ptr, i32, ptr, ptr, i32 } %.43, 3
  %.48 = call ptr %.46(ptr %.44)
  %.49 = icmp eq ptr %.48, null
  br i1 %.49, label %entry.if.if.if.if, label %entry.if.if.if.endif, !prof !0

entry.if.if.else:                                 ; preds = %entry.if.if
  %.62 = extractvalue { ptr, i32, ptr, ptr, i32 } %.33, 2
  %.63 = call ptr @numba_unpickle(ptr %.38, i32 %.40, ptr %.62)
  br label %entry.if.if.endif

entry.if.if.endif:                                ; preds = %entry.if.if.if.endif, %entry.if.if.else
  %.65 = phi ptr [ %.53, %entry.if.if.if.endif ], [ %.63, %entry.if.if.else ]
  %.66.not = icmp eq ptr %.65, null
  br i1 %.66.not, label %.30, label %entry.if.if.endif.if, !prof !0

entry.if.if.if.if:                                ; preds = %entry.if.if.if
  call void @PyErr_SetString(ptr nonnull @PyExc_RuntimeError, ptr nonnull @".const.Error creating Python tuple from runtime exception arguments.1")
  br label %common.ret

entry.if.if.if.endif:                             ; preds = %entry.if.if.if
  %.53 = call ptr @numba_runtime_build_excinfo_struct(ptr %.42, ptr nonnull %.48)
  call void @NRT_Free(ptr nonnull %.16)
  br label %entry.if.if.endif

entry.if.if.endif.if:                             ; preds = %entry.if.if.endif
  call void @numba_do_raise(ptr nonnull %.65)
  br label %.30
}

declare void @numba_gil_ensure(ptr) local_unnamed_addr

declare ptr @PyUnicode_FromString(ptr) local_unnamed_addr

declare void @PyErr_WriteUnraisable(ptr) local_unnamed_addr

declare void @numba_gil_release(ptr) local_unnamed_addr

; Function Attrs: noinline
define linkonce_odr void @NRT_decref(ptr %.1) local_unnamed_addr #2 {
.3:
  %.4 = icmp eq ptr %.1, null
  br i1 %.4, label %common.ret1, label %.3.endif, !prof !0

common.ret1:                                      ; preds = %.3, %.3.endif
  ret void

.3.endif:                                         ; preds = %.3
  fence release
  %0 = tail call i8 @llvm.x86.atomic.sub.cc.i64(ptr nonnull %.1, i64 1, i32 4)
  %1 = trunc i8 %0 to i1
  br i1 %1, label %.3.endif.if, label %common.ret1, !prof !0

.3.endif.if:                                      ; preds = %.3.endif
  fence acquire
  tail call void @NRT_MemInfo_call_dtor(ptr nonnull %.1)
  ret void
}

; Function Attrs: nounwind
declare i8 @llvm.x86.atomic.sub.cc.i64(ptr, i64, i32 immarg) #3

declare void @NRT_MemInfo_call_dtor(ptr) local_unnamed_addr

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.smax.i64(i64, i64) #4

; Function Attrs: nocallback nofree nosync nounwind speculatable willreturn memory(none)
declare i64 @llvm.umin.i64(i64, i64) #4

attributes #0 = { nofree norecurse nosync nounwind memory(argmem: readwrite) }
attributes #1 = { mustprogress nocallback nofree nounwind willreturn memory(argmem: write) }
attributes #2 = { noinline }
attributes #3 = { nounwind }
attributes #4 = { nocallback nofree nosync nounwind speculatable willreturn memory(none) }

!0 = !{!"branch_weights", i32 1, i32 99}
!1 = distinct !{!1, !2, !3}
!2 = !{!"llvm.loop.isvectorized", i32 1}
!3 = !{!"llvm.loop.unroll.runtime.disable"}
!4 = !{!"branch_weights", i32 99, i32 1}
!5 = !{i1 true}
!6 = distinct !{!6, !3, !2}

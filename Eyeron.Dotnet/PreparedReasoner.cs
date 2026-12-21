using System;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

namespace Eyeron
{
    public sealed class PreparedReasoner : IDisposable
    {
        private readonly PreparedReasonerSafeHandle _handle;

        internal PreparedReasoner(IntPtr handle)
        {
            _handle = new PreparedReasonerSafeHandle(handle);
        }

        public ReasonResult Reason(string input)
        {
            if (input == null)
            {
                throw new ArgumentNullException(nameof(input));
            }

            return ReasonUtf8(EyeronReasoner.Utf8.GetBytes(input));
        }

        public unsafe ReasonResult ReasonUtf8(byte[] input)
        {
            if (input == null)
            {
                throw new ArgumentNullException(nameof(input));
            }

            var success = false;
            _handle.DangerousAddRef(ref success);
            try
            {
                fixed (byte* inputPointer = input)
                {
                    var result = Interop.NativeMethods.prepared_reasoner_reason(
                        (void*)_handle.DangerousGetHandle(),
                        inputPointer,
                        checked((ulong)input.Length));
                    try
                    {
                        EyeronReasoner.ThrowIfError(result.status, result.error);
                        return EyeronReasoner.ConvertReasonResult(result.value);
                    }
                    finally
                    {
                        Interop.NativeMethods.reason_result_free(result);
                    }
                }
            }
            finally
            {
                if (success)
                {
                    _handle.DangerousRelease();
                }
            }
        }

        public void Dispose()
        {
            _handle.Dispose();
        }
    }

    internal sealed class PreparedReasonerSafeHandle
        : SafeHandleZeroOrMinusOneIsInvalid
    {
        internal PreparedReasonerSafeHandle(IntPtr handle)
            : base(true)
        {
            SetHandle(handle);
        }

        protected override unsafe bool ReleaseHandle()
        {
            Interop.NativeMethods.prepared_reasoner_free((void*)handle);
            return true;
        }
    }
}

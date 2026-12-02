// JNI bridge: a thin translation between the Kotlin NativeCore object and the
// transport core. JSON crosses the boundary as UTF-8 bytes, so text with emoji
// survives Android's modified UTF-8 for jstring.
#include <jni.h>

#include <memory>
#include <stdexcept>
#include <string>

#include "codync/core.h"

namespace {

struct Handle {
    JavaVM* vm = nullptr;
    jobject callback = nullptr;
    std::unique_ptr<codync::Core> core;
};

std::string from_java(JNIEnv* env, jbyteArray bytes) {
    if (bytes == nullptr) return {};
    jsize length = env->GetArrayLength(bytes);
    std::string out(static_cast<std::size_t>(length), '\0');
    if (length > 0) env->GetByteArrayRegion(bytes, 0, length, reinterpret_cast<jbyte*>(out.data()));
    return out;
}

jbyteArray to_java(JNIEnv* env, const std::string& text) {
    auto bytes = env->NewByteArray(static_cast<jsize>(text.size()));
    if (bytes == nullptr) return nullptr;
    if (!text.empty()) {
        env->SetByteArrayRegion(bytes, 0, static_cast<jsize>(text.size()),
                                reinterpret_cast<const jbyte*>(text.data()));
    }
    return bytes;
}

std::string from_java(JNIEnv* env, jstring text) {
    if (text == nullptr) return {};
    const char* chars = env->GetStringUTFChars(text, nullptr);
    if (chars == nullptr) return {};
    std::string out(chars);
    env->ReleaseStringUTFChars(text, chars);
    return out;
}

void throw_state(JNIEnv* env, const std::string& message) {
    jclass type = env->FindClass("java/lang/IllegalStateException");
    if (type != nullptr) env->ThrowNew(type, message.c_str());
}

/** Attaches this thread; the JDK and the NDK declare the out parameter differently. */
bool attach_current(JavaVM* vm, JNIEnv*& env) {
#if defined(__ANDROID__)
    return vm->AttachCurrentThread(&env, nullptr) == JNI_OK;
#else
    void* raw = nullptr;
    if (vm->AttachCurrentThread(&raw, nullptr) != JNI_OK) return false;
    env = static_cast<JNIEnv*>(raw);
    return true;
#endif
}

// Calls one callback method on the Java side, attaching this native thread when
// it is the event reader.
void dispatch_state(Handle* handle, codync::State state, const std::string& detail) {
    JNIEnv* env = nullptr;
    bool attached = false;
    if (handle->vm->GetEnv(reinterpret_cast<void**>(&env), JNI_VERSION_1_6) == JNI_EDETACHED) {
        if (!attach_current(handle->vm, env)) return;
        attached = true;
    }
    jclass type = env->GetObjectClass(handle->callback);
    if (type != nullptr) {
        jmethodID method = env->GetMethodID(type, "onState", "(ILjava/lang/String;)V");
        if (method != nullptr) {
            jstring text = env->NewStringUTF(detail.c_str());
            env->CallVoidMethod(handle->callback, method, static_cast<jint>(state), text);
            if (text != nullptr) env->DeleteLocalRef(text);
            if (env->ExceptionCheck()) env->ExceptionClear();
        }
        env->DeleteLocalRef(type);
    }
    if (attached) handle->vm->DetachCurrentThread();
}

void dispatch_event(Handle* handle, const std::string& json) {
    JNIEnv* env = nullptr;
    bool attached = false;
    if (handle->vm->GetEnv(reinterpret_cast<void**>(&env), JNI_VERSION_1_6) == JNI_EDETACHED) {
        if (!attach_current(handle->vm, env)) return;
        attached = true;
    }
    jclass type = env->GetObjectClass(handle->callback);
    if (type != nullptr) {
        jmethodID method = env->GetMethodID(type, "onEvent", "([B)V");
        if (method != nullptr) {
            jbyteArray bytes = to_java(env, json);
            if (bytes != nullptr) {
                env->CallVoidMethod(handle->callback, method, bytes);
                env->DeleteLocalRef(bytes);
            }
            if (env->ExceptionCheck()) env->ExceptionClear();
        }
        env->DeleteLocalRef(type);
    }
    if (attached) handle->vm->DetachCurrentThread();
}

Handle* handle_of(jlong pointer) {
    return reinterpret_cast<Handle*>(static_cast<intptr_t>(pointer));
}

}  // namespace

extern "C" {

JNIEXPORT jlong JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeCreate(JNIEnv* env, jobject, jobject callback) {
    auto handle = std::make_unique<Handle>();
    env->GetJavaVM(&handle->vm);
    handle->callback = env->NewGlobalRef(callback);
    Handle* raw = handle.get();
    handle->core = std::make_unique<codync::Core>(
        [raw](const std::string& json) { dispatch_event(raw, json); },
        [raw](codync::State state, const std::string& detail) { dispatch_state(raw, state, detail); });
    return static_cast<jlong>(reinterpret_cast<intptr_t>(handle.release()));
}

JNIEXPORT void JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeConfigure(JNIEnv* env, jobject, jlong pointer,
                                                                     jstring host, jint port, jstring token) {
    Handle* handle = handle_of(pointer);
    if (handle == nullptr) return;
    try {
        handle->core->configure(from_java(env, host), static_cast<int>(port), from_java(env, token));
    } catch (const std::exception& error) {
        throw_state(env, error.what());
    }
}

JNIEXPORT jbyteArray JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeCall(JNIEnv* env, jobject, jlong pointer,
                                                                jstring method, jbyteArray body) {
    Handle* handle = handle_of(pointer);
    if (handle == nullptr) {
        throw_state(env, "core is gone");
        return nullptr;
    }
    try {
        std::string answer = handle->core->call(from_java(env, method), from_java(env, body));
        return to_java(env, answer);
    } catch (const std::exception& error) {
        throw_state(env, error.what());
        return nullptr;
    }
}

JNIEXPORT void JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeStartEvents(JNIEnv*, jobject, jlong pointer,
                                                                      jlong since) {
    Handle* handle = handle_of(pointer);
    if (handle == nullptr) return;
    handle->core->start_events(static_cast<int64_t>(since));
}

JNIEXPORT void JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeStopEvents(JNIEnv*, jobject, jlong pointer) {
    Handle* handle = handle_of(pointer);
    if (handle == nullptr) return;
    handle->core->stop_events();
}

JNIEXPORT void JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeReconnect(JNIEnv*, jobject, jlong pointer) {
    Handle* handle = handle_of(pointer);
    if (handle == nullptr) return;
    handle->core->reconnect();
}

JNIEXPORT jint JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeState(JNIEnv*, jobject, jlong pointer) {
    Handle* handle = handle_of(pointer);
    if (handle == nullptr) return 0;
    return static_cast<jint>(handle->core->state());
}

JNIEXPORT void JNICALL
Java_com_zerospirit79_codync_tailnet_core_NativeCore_nativeDestroy(JNIEnv* env, jobject, jlong pointer) {
    Handle* handle = handle_of(pointer);
    if (handle == nullptr) return;
    handle->core->stop_events();
    handle->core.reset();
    if (handle->callback != nullptr) env->DeleteGlobalRef(handle->callback);
    delete handle;
}

}  // extern "C"

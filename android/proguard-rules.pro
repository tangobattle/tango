# What native code calls by name through JNI, which R8 can't see: the app's
# own Kotlin, anypad's, and GameActivity's.
-keep class net.n1gp.tango.** { *; }
-keep class anypad.Gamepads { *; }
-keep class com.google.androidgamesdk.** { *; }

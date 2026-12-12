# UniFFI generates JNA direct-mapping interfaces that must survive shrinking.
-keep class uniffi.** { *; }
-keep class com.sun.jna.** { *; }
-dontwarn com.sun.jna.**
-keep class app.tgcloud.drive.** { *; }

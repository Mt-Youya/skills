package com.example;

public final class App {
    private App() {}

    public static String greet() {
        return "hello";
    }

    public static void main(String[] args) {
        System.out.println(greet());
    }
}

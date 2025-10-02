<template>
  <v-layout class="rounded rounded-md border">
    <v-main>
    </v-main>
    <v-navigation-drawer class="w-33 pa4" v-model="is_logged_in" permanent location="left">
      <BracketPicker />
    </v-navigation-drawer>
    <login-panel v-model="is_logged_in"/>
    <theme-switcher />
  </v-layout>
</template>

<script setup lang="ts">
import { ref } from "vue";
import LoginPanel from "./components/LoginPanel.vue";
import ThemeSwitcher from "./components/ThemeSwitcher.vue";
import BracketPicker from "./components/BracketPicker.vue";

const is_logged_in = ref(false);
</script>

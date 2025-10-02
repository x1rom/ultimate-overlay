<template>
  <v-fab icon class="ml-n15" @click="toggle_theme" app location="bottom right">
    <v-icon v-if="is_dark" icon="mdi-white-balance-sunny"/>
    <v-icon v-else icon="mdi-weather-night"/>
  </v-fab>
</template>

<script setup lang="ts">
import { ref } from 'vue';
import { useTheme } from 'vuetify';

const is_dark = ref(true);
const theme = useTheme();

function toggle_theme() {
  is_dark.value = !is_dark.value;
  theme.global.name.value = theme.global.current.value.dark ? 'light' : 'dark';
}
</script>
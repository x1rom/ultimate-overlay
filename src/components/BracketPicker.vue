<template>
    <v-container class="pa-2">
      <v-autocomplete label="Tournament" :items="tournaments" v-model="selected" auto-select-first 
      @update:search="searchTournaments" item-title="name"
      ></v-autocomplete>
    </v-container>
</template>

<script setup lang="ts">
import { Ref, ref } from "vue";
import { Tournament } from "../types";
import { invoke } from "@tauri-apps/api/core";

const tournaments: Ref<Tournament[]> = ref([]);
const selected: Ref<Tournament | null> = ref(null);

async function searchTournaments(query: string) {
  if (query.length < 3) {
    tournaments.value = [];
    return;
  }
  try {
    const results = await invoke<Tournament[]>("search_tournament", { name: query });
    tournaments.value = results;
  } catch (error) {
    console.error("Error searching tournaments:", error);
    tournaments.value = [];
  }
}

</script>
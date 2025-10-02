<template>
  <v-menu transition="scroll-y-reverse-transition" location="bottom right" origin="bottom right">
    <template v-slot:activator="{props}">
      <v-fab id="loginButton" icon app location="bottom right" v-bind="props">
        <v-avatar v-if="model" :image="avatar_image"></v-avatar>
        <v-avatar v-else image="startgg_logo.svg"></v-avatar>
      </v-fab>
    </template>
    <v-card class="pa-2 ma-2" v-if="model">
      <v-card-text class="text-button mx-auto text-center">
        Logged in as: <span class="font-weight-bold">{{name}}</span>
      </v-card-text>
      <v-btn class="mx-auto float-right" @click="logout">
        Logout
      </v-btn>
    </v-card>
    <v-card class="pa-2 ma-2" v-else>
      <v-card-text class="text-button mx-auto text-center">
        Not logged in
      </v-card-text>
      <v-btn class="mx-auto float-right" @click="login">
        Login
      </v-btn>
    </v-card>
  </v-menu>
</template>

<script setup lang="ts">
import { openUrl } from '@tauri-apps/plugin-opener';
import { listen } from '@tauri-apps/api/event';
import { Ref, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { User } from '../types';

const model = defineModel({default: false});

const open = ref(true);

const name: Ref<string|undefined> = ref('');
const avatar_image: Ref<string|undefined> = ref('')

listen('login', async () => {
  try{
    let user: User = await invoke('get_current_user');
    model.value = true;
    name.value = user.player?.gamer_tag;
    avatar_image.value = user.images ? user.images[0].url : undefined;
  }catch(e){
    model.value = false;
  }
});

async function login() {
  await openUrl("https://start.gg/oauth/authorize?response_type=code&client_id=305&scope=user.identity&redirect_uri=http%3A%2F%2F127.0.0.1%3A12821%2Foauth");
}
async function logout() {
  await invoke('logout');
  model.value = false;
}
</script>
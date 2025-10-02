export interface User {
    player?: Player,
    images?: Image[],
    gender_pronoun?: string
}

export interface Player {
    gamer_tag?: string,
    prefix?: string,
}

export interface Image {
    url?: string,
    type?: string
}

export interface Tournament {
    id?: number,
    name?: string,
}